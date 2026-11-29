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

    use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError, HMODULE};
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
        LoadLibraryExW,
    };
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    use super::*;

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
    /// No packet-read or transmit functions are exposed in this stage.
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
