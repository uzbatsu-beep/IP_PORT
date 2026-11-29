use super::Adapter;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureDevice {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NpcapError {
    Missing,
    Loader(u32),
    MissingSymbol(&'static str),
    NotNpcap,
    Enumeration(String),
    AmbiguousAdapter,
    AdapterNotFound,
    InvalidDevice,
    Capacity,
    Active(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CaptureCapability {
    Ethernet,
    UnsupportedLink(i32),
    OpenFailed(String),
    PermissionDenied(String),
    ActivationFailed(i32, String),
    Warning(i32, String),
}

/// Exact NPF GUID association only, no matching by friendly name or IP.
pub fn match_capture_device<'a>(
    adapter: &Adapter,
    devices: &'a [CaptureDevice],
) -> Result<&'a CaptureDevice, NpcapError> {
    let guid = adapter.system_name.as_str();
    if guid.len() != 38 || !guid.starts_with('{') || !guid.ends_with('}') {
        return Err(NpcapError::AdapterNotFound);
    }
    let expected = format!(r"\Device\NPF_{guid}");
    let mut matches = devices
        .iter()
        .filter(|d| d.name.eq_ignore_ascii_case(&expected));
    let first = matches.next().ok_or(NpcapError::AdapterNotFound)?;
    if matches.next().is_some() {
        return Err(NpcapError::AmbiguousAdapter);
    }
    Ok(first)
}

#[cfg(windows)]
mod native {
    use std::ffi::{CStr, CString, OsString, c_char, c_int, c_void};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::PathBuf;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError, HMODULE};
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LoadLibraryExW,
    };
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    use super::*;
    use crate::discovery::{ActiveOutcome, ActiveRequest, RouteQuery, frames, windows};

    #[repr(C)]
    struct PcapIf {
        next: *mut PcapIf,
        name: *mut c_char,
        description: *mut c_char,
        addresses: *mut c_void,
        flags: u32,
    }

    type RawProc = unsafe extern "system" fn() -> isize;
    type Version = unsafe extern "C" fn() -> *const c_char;
    type Find = unsafe extern "C" fn(*mut *mut PcapIf, *mut c_char) -> c_int;
    type Free = unsafe extern "C" fn(*mut PcapIf);
    type Create = unsafe extern "C" fn(*const c_char, *mut c_char) -> *mut c_void;
    type SetInt = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
    type Activate = unsafe extern "C" fn(*mut c_void) -> c_int;
    type Close = unsafe extern "C" fn(*mut c_void);
    type GetError = unsafe extern "C" fn(*mut c_void) -> *const c_char;
    type Datalink = unsafe extern "C" fn(*mut c_void) -> c_int;
    type Nonblock = unsafe extern "C" fn(*mut c_void, c_int, *mut c_char) -> c_int;
    type SendPacket = unsafe extern "C" fn(*mut c_void, *const u8, c_int) -> c_int;
    type NextPacket =
        unsafe extern "C" fn(*mut c_void, *mut *const PacketHeader, *mut *const u8) -> c_int;

    // Windows timeval uses 32-bit long fields on x64 (LLP64).
    #[repr(C)]
    struct PacketHeader {
        seconds: i32,
        microseconds: i32,
        captured: u32,
        original: u32,
    }

    struct Library(HMODULE);

    impl Drop for Library {
        fn drop(&mut self) {
            // SAFETY: handle belongs to this successful LoadLibraryExW call.
            unsafe { FreeLibrary(self.0) };
        }
    }

    struct Devices {
        head: *mut PcapIf,
        free: Free,
    }

    impl Drop for Devices {
        fn drop(&mut self) {
            if !self.head.is_null() {
                // SAFETY: pcap_findalldevs allocated this linked list.
                unsafe { (self.free)(self.head) };
            }
        }
    }

    struct Handle {
        ptr: *mut c_void,
        close: Close,
    }

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: the handle belongs to a successful pcap_create call.
            unsafe { (self.close)(self.ptr) };
        }
    }

    fn system_npcap_path() -> Result<PathBuf, NpcapError> {
        let mut buffer = [0_u16; 32768];
        // SAFETY: the buffer is writable for its stated length.
        let len = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
        if len == 0 {
            // SAFETY: GetLastError has no preconditions.
            return Err(NpcapError::Loader(unsafe { GetLastError() }));
        }
        if len as usize >= buffer.len() {
            return Err(NpcapError::Capacity);
        }
        Ok(PathBuf::from(OsString::from_wide(&buffer[..len as usize]))
            .join("Npcap")
            .join("wpcap.dll"))
    }

    fn errbuf_text(buffer: &[c_char; 256]) -> String {
        let bytes: Vec<u8> = buffer
            .iter()
            .take_while(|&&b| b != 0)
            .map(|&b| b as u8)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// The module outlives every function pointer and transient pcap handle.
    /// Active discovery is explicit, single-target and scoped.
    pub struct NpcapRuntime {
        _library: Library,
        version: String,
        find: Find,
        free: Free,
        create: Create,
        snaplen: SetInt,
        promisc: SetInt,
        timeout: SetInt,
        activate: Activate,
        close: Close,
        error: GetError,
        datalink: Datalink,
    }

    impl NpcapRuntime {
        pub fn load() -> Result<Self, NpcapError> {
            let path = system_npcap_path()?;
            match path.try_exists() {
                Ok(false) => return Err(NpcapError::Missing),
                Err(error) => {
                    return Err(NpcapError::Loader(error.raw_os_error().unwrap_or(1) as u32));
                }
                Ok(true) => {}
            }
            let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
            // SAFETY: absolute, NUL-terminated system path; restricted DLL search.
            // No process-wide search-path mutation or current-directory fallback.
            let module = unsafe {
                LoadLibraryExW(
                    wide.as_ptr(),
                    ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            };
            if module.is_null() {
                // SAFETY: GetLastError has no preconditions.
                return Err(NpcapError::Loader(unsafe { GetLastError() }));
            }
            let library = Library(module);
            macro_rules! symbol {
                ($name:literal, $ty:ty) => {{
                    // SAFETY: exported C ABI signatures are defined by Npcap.
                    let raw = unsafe { GetProcAddress(module, concat!($name, "\0").as_ptr()) }
                        .ok_or(NpcapError::MissingSymbol($name))?;
                    // SAFETY: the resolved export has the specified function signature.
                    unsafe { std::mem::transmute::<RawProc, $ty>(raw) }
                }};
            }
            let version_fn = symbol!("pcap_lib_version", Version);
            // SAFETY: Npcap returns a static NUL-terminated version string.
            let version = unsafe {
                let value = version_fn();
                if value.is_null() {
                    return Err(NpcapError::NotNpcap);
                }
                CStr::from_ptr(value).to_string_lossy().into_owned()
            };
            if !version.to_ascii_lowercase().contains("npcap") {
                return Err(NpcapError::NotNpcap);
            }
            Ok(Self {
                _library: library,
                version,
                find: symbol!("pcap_findalldevs", Find),
                free: symbol!("pcap_freealldevs", Free),
                create: symbol!("pcap_create", Create),
                snaplen: symbol!("pcap_set_snaplen", SetInt),
                promisc: symbol!("pcap_set_promisc", SetInt),
                timeout: symbol!("pcap_set_timeout", SetInt),
                activate: symbol!("pcap_activate", Activate),
                close: symbol!("pcap_close", Close),
                error: symbol!("pcap_geterr", GetError),
                datalink: symbol!("pcap_datalink", Datalink),
            })
        }

        pub fn version(&self) -> &str {
            &self.version
        }

        pub fn devices(&self) -> Result<Vec<CaptureDevice>, NpcapError> {
            let mut head = ptr::null_mut();
            let mut error = [0; 256];
            // SAFETY: writable list output and PCAP_ERRBUF_SIZE buffer.
            let result = unsafe { (self.find)(&mut head, error.as_mut_ptr()) };
            if result != 0 {
                return Err(NpcapError::Enumeration(errbuf_text(&error)));
            }
            let owner = Devices {
                head,
                free: self.free,
            };
            let mut cursor = owner.head;
            let mut devices = Vec::new();
            // SAFETY: list and its strings remain alive in owner until return.
            unsafe {
                while let Some(row) = cursor.as_ref() {
                    if devices.len() >= 4096 {
                        return Err(NpcapError::Capacity);
                    }
                    if row.name.is_null() {
                        return Err(NpcapError::InvalidDevice);
                    }
                    devices.push(CaptureDevice {
                        name: CStr::from_ptr(row.name).to_string_lossy().into_owned(),
                        description: if row.description.is_null() {
                            String::new()
                        } else {
                            CStr::from_ptr(row.description)
                                .to_string_lossy()
                                .into_owned()
                        },
                    });
                    cursor = row.next;
                }
            }
            Ok(devices)
        }

        /// Explicit diagnostic only; call on a worker. Opens one selected,
        /// exactly mapped adapter without promiscuous mode, then closes it.
        /// Npcap itself may prompt for elevation in administrator-only mode.
        /// No packet reads, sends, or claim of injection capability.
        pub fn probe_adapter(&self, adapter: &Adapter) -> Result<CaptureCapability, NpcapError> {
            let devices = self.devices()?;
            let device = match_capture_device(adapter, &devices)?;
            let name = CString::new(device.name.as_str()).map_err(|_| NpcapError::InvalidDevice)?;
            let mut error = [0; 256];
            // SAFETY: NUL-terminated device name and writable error buffer.
            let ptr = unsafe { (self.create)(name.as_ptr(), error.as_mut_ptr()) };
            if ptr.is_null() {
                return Ok(CaptureCapability::OpenFailed(errbuf_text(&error)));
            }
            let handle = Handle {
                ptr,
                close: self.close,
            };
            // SAFETY: handle is valid and owned until the end of this call.
            unsafe {
                for (setter, value) in [(self.snaplen, 128), (self.promisc, 0), (self.timeout, 100)]
                {
                    let code = setter(handle.ptr, value);
                    if code != 0 {
                        return Ok(CaptureCapability::ActivationFailed(
                            code,
                            self.message(handle.ptr),
                        ));
                    }
                }
                let code = (self.activate)(handle.ptr);
                if code == -8 || code == -11 {
                    return Ok(CaptureCapability::PermissionDenied(
                        self.message(handle.ptr),
                    ));
                }
                if code < 0 {
                    return Ok(CaptureCapability::ActivationFailed(
                        code,
                        self.message(handle.ptr),
                    ));
                }
                if code > 0 {
                    return Ok(CaptureCapability::Warning(code, self.message(handle.ptr)));
                }
                let link = (self.datalink)(handle.ptr);
                Ok(if link == 1 {
                    CaptureCapability::Ethernet
                } else {
                    CaptureCapability::UnsupportedLink(link)
                })
            }
        }

        /// Run one explicit on-link probe on a worker. No retries or packet
        /// logging. Deadline covers receive polling; native open/send/close
        /// cannot be forcibly interrupted safely by this library.
        pub fn probe_neighbor(
            &mut self,
            request: ActiveRequest,
            timeout: Duration,
            cancelled: &AtomicBool,
        ) -> Result<ActiveOutcome, NpcapError> {
            let stopped = || cancelled.load(Ordering::Acquire);
            if stopped() {
                return Ok(ActiveOutcome::Cancelled);
            }
            if timeout.is_zero() || timeout > Duration::from_secs(5) {
                return Err(NpcapError::Active("invalid probe timeout".into()));
            }
            let route = request.route();
            let adapters = windows::adapters()
                .map_err(|e| NpcapError::Active(format!("adapter snapshot: {e:?}")))?;
            let adapter = adapters
                .iter()
                .find(|a| a.key == route.adapter)
                .ok_or(NpcapError::AdapterNotFound)?;
            if adapter.physical_address.as_slice() != request.mac().octets()
                || adapter.oper_status != 1
            {
                return Err(NpcapError::Active("adapter changed".into()));
            }
            let query = RouteQuery {
                source: Some(route.source),
                destination: route.destination,
                adapter: Some(route.adapter),
            };
            let current = windows::best_route(&adapters, query)
                .map_err(|e| NpcapError::Active(format!("route snapshot: {e:?}")))?;
            if current != route {
                return Err(NpcapError::Active("route changed".into()));
            }
            macro_rules! active_symbol {
                ($name:literal, $ty:ty) => {{
                    // SAFETY: the loaded Npcap module owns the named ABI export.
                    let raw =
                        unsafe { GetProcAddress(self._library.0, concat!($name, "\0").as_ptr()) }
                            .ok_or(NpcapError::MissingSymbol($name))?;
                    // SAFETY: export signature matches the declared Npcap C ABI.
                    unsafe { std::mem::transmute::<RawProc, $ty>(raw) }
                }};
            }
            let nonblock = active_symbol!("pcap_setnonblock", Nonblock);
            let send = active_symbol!("pcap_sendpacket", SendPacket);
            let next = active_symbol!("pcap_next_ex", NextPacket);
            let devices = self.devices()?;
            let device = match_capture_device(adapter, &devices)?;
            let name = CString::new(device.name.as_str()).map_err(|_| NpcapError::InvalidDevice)?;
            let mut error = [0; 256];
            if stopped() {
                return Ok(ActiveOutcome::Cancelled);
            }
            // SAFETY: valid device string and writable PCAP_ERRBUF_SIZE buffer.
            let ptr = unsafe { (self.create)(name.as_ptr(), error.as_mut_ptr()) };
            if ptr.is_null() {
                return Err(NpcapError::Active(errbuf_text(&error)));
            }
            let handle = Handle {
                ptr,
                close: self.close,
            };
            let frame = frames::solicitation(request)
                .ok_or_else(|| NpcapError::Active("invalid request family".into()))?;
            // SAFETY: this call exclusively owns the live pcap handle. Packet
            // pointers are consumed before the next read and never retained.
            unsafe {
                for (setter, value) in [(self.snaplen, 1514), (self.promisc, 0), (self.timeout, 10)]
                {
                    if setter(handle.ptr, value) != 0 {
                        return Err(NpcapError::Active(self.message(handle.ptr)));
                    }
                }
                if stopped() {
                    return Ok(ActiveOutcome::Cancelled);
                }
                if (self.activate)(handle.ptr) != 0 || (self.datalink)(handle.ptr) != 1 {
                    return Err(NpcapError::Active(
                        "activation warning/error or unsupported link".into(),
                    ));
                }
                if nonblock(handle.ptr, 1, error.as_mut_ptr()) != 0 {
                    return Err(NpcapError::Active(errbuf_text(&error)));
                }
                if stopped() {
                    return Ok(ActiveOutcome::Cancelled);
                }
                if send(handle.ptr, frame.as_ptr(), frame.len() as c_int) != 0 {
                    return Err(NpcapError::Active(self.message(handle.ptr)));
                }
                let deadline = Instant::now() + timeout;
                loop {
                    if stopped() {
                        return Ok(ActiveOutcome::Cancelled);
                    }
                    if Instant::now() >= deadline {
                        return Ok(ActiveOutcome::TimedOut);
                    }
                    let mut header = ptr::null();
                    let mut data = ptr::null();
                    match next(handle.ptr, &mut header, &mut data) {
                        0 => std::thread::sleep(Duration::from_millis(2)),
                        1 => {
                            if header.is_null() || data.is_null() {
                                return Err(NpcapError::InvalidDevice);
                            }
                            let size = (*header).captured as usize;
                            if size > 1514 || (*header).captured > (*header).original {
                                return Err(NpcapError::InvalidDevice);
                            }
                            let bytes = std::slice::from_raw_parts(data, size);
                            if let Some(mac) = frames::reply(request, bytes) {
                                if stopped() {
                                    return Ok(ActiveOutcome::Cancelled);
                                }
                                if Instant::now() >= deadline {
                                    return Ok(ActiveOutcome::TimedOut);
                                }
                                return Ok(ActiveOutcome::Reply(mac));
                            }
                        }
                        _ => return Err(NpcapError::Active(self.message(handle.ptr))),
                    }
                }
            }
        }

        unsafe fn message(&self, handle: *mut c_void) -> String {
            // SAFETY: caller owns the live handle; pcap_geterr returns its string.
            unsafe {
                let value = (self.error)(handle);
                if value.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(value).to_string_lossy().into_owned()
                }
            }
        }
    }
}

#[cfg(windows)]
pub use native::NpcapRuntime;
