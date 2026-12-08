//! Unified, versioned UI preferences. Legacy files are read-only migration inputs.
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;

use super::theme::Appearance;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    English,
    Russian,
}

impl Language {
    pub fn text(self, english: &'static str, russian: &'static str) -> &'static str {
        match self {
            Self::English => english,
            Self::Russian => russian,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub appearance: Appearance,
    pub language: Language,
}

#[derive(Serialize)]
struct SettingsFile {
    schema_version: u32,
    #[serde(flatten)]
    values: AppSettings,
}

#[derive(Deserialize)]
struct LegacyAppearance {
    appearance: Appearance,
}

#[derive(Deserialize)]
struct LegacyLanguage {
    language: Language,
}

fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

fn read_versioned<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(4097).read_to_end(&mut bytes)?;
    if bytes.len() > 4096 {
        return Err(invalid("Settings file exceeds 4 KiB"));
    }
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(invalid)?;
    if value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        != Some(1)
    {
        return Err(invalid("Unsupported settings schema"));
    }
    serde_json::from_value(value).map(Some).map_err(invalid)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum SaveStatus {
    #[default]
    Defaults,
    Saved,
    Saving,
    Failed(String),
    RecoveryRequired(String),
}

pub struct Startup {
    pub values: AppSettings,
    path: Option<PathBuf>,
    status: SaveStatus,
    migrate: bool,
}

impl Startup {
    /// Called before the GUI event loop. No writes on this path.
    pub fn load() -> Self {
        let path = crate::oui_store::default_dir()
            .and_then(|dir| dir.parent().map(|root| root.join("settings.json")));
        match path {
            Some(path) => Self::from_path(path),
            None => Self {
                values: AppSettings::default(),
                path: None,
                status: SaveStatus::Failed("Settings directory unavailable".to_owned()),
                migrate: false,
            },
        }
    }

    fn from_path(path: PathBuf) -> Self {
        let mut startup = Self {
            values: AppSettings::default(),
            path: Some(path.clone()),
            status: SaveStatus::Defaults,
            migrate: false,
        };
        match read_versioned::<AppSettings>(&path) {
            Ok(Some(values)) => {
                startup.values = values;
                startup.status = SaveStatus::Saved;
            }
            Err(error) => {
                // Never silently fall back to stale legacy data or overwrite
                // a damaged/newer unified file.
                startup.status = SaveStatus::RecoveryRequired(format!("settings.json: {error}"));
            }
            Ok(None) => {
                let mut errors = Vec::new();
                match read_versioned::<LegacyAppearance>(&path.with_file_name("appearance.json")) {
                    Ok(Some(old)) => {
                        startup.values.appearance = old.appearance;
                        startup.migrate = true;
                    }
                    Ok(None) => {}
                    Err(error) => errors.push(format!("appearance.json: {error}")),
                }
                match read_versioned::<LegacyLanguage>(
                    &path.with_file_name("workspace-language.json"),
                ) {
                    Ok(Some(old)) => {
                        startup.values.language = old.language;
                        startup.migrate = true;
                    }
                    Ok(None) => {}
                    Err(error) => errors.push(format!("workspace-language.json: {error}")),
                }
                if !errors.is_empty() {
                    startup.status = SaveStatus::RecoveryRequired(errors.join("; "));
                    startup.migrate = false;
                }
            }
        }
        startup
    }
}

fn unique_path(path: &Path, suffix: &str) -> io::Result<PathBuf> {
    static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    Ok(path.with_file_name(format!(
        "settings-{}-{nonce}-{sequence}.{suffix}",
        std::process::id()
    )))
}

fn preserve_invalid(path: &Path) -> io::Result<()> {
    // Explicit recovery only. Preserve even unsupported/oversized files byte for byte.
    let mut source = File::open(path)?;
    let backup = unique_path(path, "backup.json")?;
    let mut target = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&backup)?;
    let result = io::copy(&mut source, &mut target).and_then(|_| target.sync_all());
    drop(target);
    if result.is_err() {
        let _ = fs::remove_file(backup);
    }
    result
}

fn save(path: &Path, values: AppSettings, recover: bool) -> io::Result<()> {
    match read_versioned::<AppSettings>(path) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::InvalidData && recover => {
            preserve_invalid(path)?;
        }
        Err(error) => return Err(error),
    }
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::other("Missing settings directory"))?;
    fs::create_dir_all(dir)?;
    let bytes = serde_json::to_vec_pretty(&SettingsFile {
        schema_version: 1,
        values,
    })
    .map_err(io::Error::other)?;
    let pending = unique_path(path, "tmp")?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)?;
    let result = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&pending, path));
    if result.is_err() {
        let _ = fs::remove_file(pending);
    }
    result
}

struct Request {
    revision: u64,
    values: AppSettings,
    recover: bool,
}

type Completion = (u64, SaveStatus);

struct Worker {
    requests: Option<mpsc::Sender<Request>>,
    completions: mpsc::Receiver<Completion>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    fn start(path: PathBuf, ctx: egui::Context) -> io::Result<Self> {
        let (tx, rx) = mpsc::channel::<Request>();
        let (result_tx, result_rx) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("settings-save".to_owned())
            .spawn(move || {
                while let Ok(mut latest) = rx.recv() {
                    // Coalesce bursts, retaining an explicitly authorized recovery.
                    for mut next in rx.try_iter() {
                        next.recover |= latest.recover;
                        latest = next;
                    }
                    let status = match save(&path, latest.values, latest.recover) {
                        Ok(()) => SaveStatus::Saved,
                        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                            SaveStatus::RecoveryRequired(error.to_string())
                        }
                        Err(error) => SaveStatus::Failed(error.to_string()),
                    };
                    if result_tx.send((latest.revision, status)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })?;
        Ok(Self {
            requests: Some(tx),
            completions: result_rx,
            thread: Some(thread),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Closing the sender drains queued writes. Join only during shutdown;
        // normal UI frames never wait for disk I/O.
        drop(self.requests.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
pub struct Persistence {
    worker: Option<Worker>,
    revision: u64,
    pub status: SaveStatus,
}

impl Persistence {
    pub fn start(startup: Startup, ctx: &egui::Context) -> Self {
        let mut result = Self {
            status: startup.status,
            ..Default::default()
        };
        if let Some(path) = startup.path {
            match Worker::start(path, ctx.clone()) {
                Ok(worker) => result.worker = Some(worker),
                Err(error) => {
                    if !matches!(result.status, SaveStatus::RecoveryRequired(_)) {
                        result.status = SaveStatus::Failed(error.to_string());
                    }
                }
            }
        }
        if startup.migrate {
            result.request(startup.values, false);
        }
        result
    }

    pub fn request(&mut self, values: AppSettings, recover: bool) {
        if matches!(self.status, SaveStatus::RecoveryRequired(_)) && !recover {
            return;
        }
        self.revision += 1;
        self.status = match self
            .worker
            .as_ref()
            .and_then(|worker| worker.requests.as_ref())
        {
            Some(tx)
                if tx
                    .send(Request {
                        revision: self.revision,
                        values,
                        recover,
                    })
                    .is_ok() =>
            {
                SaveStatus::Saving
            }
            _ => SaveStatus::Failed("Settings save worker unavailable".to_owned()),
        };
    }

    pub fn poll(&mut self) {
        if let Some(worker) = &self.worker {
            for (revision, status) in worker.completions.try_iter() {
                if revision == self.revision {
                    self.status = status;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{Palette, Theme};
    use crate::ui::tokens::Density;

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            let path = unique_path(&std::env::temp_dir().join("settings.json"), "test").unwrap();
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn settings(&self) -> PathBuf {
            self.0.join("settings.json")
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn custom() -> AppSettings {
        AppSettings {
            appearance: Appearance {
                theme: Theme::Light,
                palette: Palette::Teal,
                density: Density::Compact,
            },
            language: Language::Russian,
        }
    }

    #[test]
    fn round_trip_all_preferences_and_default() {
        let dir = Temp::new();
        let path = dir.settings();
        assert_eq!(
            Startup::from_path(path.clone()).values,
            AppSettings::default()
        );
        assert!(!path.exists());
        for theme in [Theme::Dark, Theme::Light] {
            for palette in Palette::ALL {
                for density in [Density::Standard, Density::Compact] {
                    for language in [Language::English, Language::Russian] {
                        let settings = AppSettings {
                            appearance: Appearance {
                                theme,
                                palette,
                                density,
                            },
                            language,
                        };
                        save(&path, settings, false).unwrap();
                        assert_eq!(Startup::from_path(path.clone()).values, settings);
                    }
                }
            }
        }
        save(&path, AppSettings::default(), false).unwrap();
        assert_eq!(Startup::from_path(path).values, AppSettings::default());
    }

    #[test]
    fn legacy_migration_preserves_bytes_and_unified_takes_precedence() {
        let dir = Temp::new();
        let path = dir.settings();
        let appearance = dir.0.join("appearance.json");
        let language = dir.0.join("workspace-language.json");
        let old_a = br#"{"schema_version":1,"appearance":{"theme":"light","palette":"teal","density":"compact"}}"#;
        let old_l = br#"{"schema_version":1,"language":"russian"}"#;
        fs::write(&appearance, old_a).unwrap();
        fs::write(&language, old_l).unwrap();
        let startup = Startup::from_path(path.clone());
        assert!(startup.migrate);
        assert_eq!(startup.values, custom());
        drop(Persistence::start(startup, &egui::Context::default()));
        assert_eq!(Startup::from_path(path.clone()).values, custom());
        assert_eq!(fs::read(&appearance).unwrap(), old_a);
        assert_eq!(fs::read(&language).unwrap(), old_l);
        save(&path, AppSettings::default(), false).unwrap();
        assert_eq!(Startup::from_path(path).values, AppSettings::default());
    }

    #[test]
    fn partial_legacy_and_invalid_legacy_never_auto_overwrite() {
        let dir = Temp::new();
        let path = dir.settings();
        let appearance = dir.0.join("appearance.json");
        let language = dir.0.join("workspace-language.json");
        fs::write(&language, br#"{"schema_version":1,"language":"russian"}"#).unwrap();
        let startup = Startup::from_path(path.clone());
        assert!(startup.migrate);
        assert_eq!(startup.values.language, Language::Russian);
        assert_eq!(startup.values.appearance, Appearance::default());
        fs::remove_file(&language).unwrap();
        fs::write(
            &appearance,
            br#"{"schema_version":1,"appearance":{"theme":"light","palette":"teal"}}"#,
        )
        .unwrap();
        let startup = Startup::from_path(path.clone());
        assert!(startup.migrate);
        assert_eq!(startup.values.appearance.density, Density::Standard);
        assert_eq!(startup.values.language, Language::English);
        fs::write(&language, b"broken").unwrap();
        let startup = Startup::from_path(path.clone());
        assert!(!startup.migrate);
        assert_eq!(startup.values.appearance.theme, Theme::Light);
        let mut persistence = Persistence::start(startup, &egui::Context::default());
        assert!(matches!(
            persistence.status,
            SaveStatus::RecoveryRequired(_)
        ));
        persistence.request(custom(), false);
        assert!(matches!(
            persistence.status,
            SaveStatus::RecoveryRequired(_)
        ));
        assert!(!path.exists());
        persistence.request(custom(), true);
        drop(persistence);
        assert_eq!(Startup::from_path(path).values, custom());
        assert_eq!(fs::read(language).unwrap(), b"broken");
    }

    #[test]
    fn corrupt_or_future_unified_is_preserved_until_explicit_recovery() {
        for bytes in [
            b"broken".to_vec(),
            br#"{"schema_version":1,"appearance":{},"language":"invalid"}"#.to_vec(),
            br#"{"schema_version":99,"appearance":{},"language":"english"}"#.to_vec(),
            vec![b'x'; 4097],
        ] {
            let dir = Temp::new();
            let path = dir.settings();
            fs::write(&path, &bytes).unwrap();
            let startup = Startup::from_path(path.clone());
            assert!(matches!(startup.status, SaveStatus::RecoveryRequired(_)));
            assert!(save(&path, custom(), false).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
            save(&path, custom(), true).unwrap();
            assert_eq!(Startup::from_path(path).values, custom());
            let backup = fs::read_dir(&dir.0)
                .unwrap()
                .filter_map(Result::ok)
                .find(|entry| {
                    entry
                        .file_name()
                        .to_string_lossy()
                        .ends_with(".backup.json")
                })
                .unwrap();
            assert_eq!(fs::read(backup.path()).unwrap(), bytes);
        }
    }

    #[test]
    fn latest_snapshot_survives_shutdown_and_failed_write_can_retry() {
        let dir = Temp::new();
        let path = dir.settings();
        let mut persistence =
            Persistence::start(Startup::from_path(path.clone()), &egui::Context::default());
        for _ in 0..32 {
            persistence.request(custom(), false);
            persistence.request(AppSettings::default(), false);
        }
        persistence.request(custom(), false);
        drop(persistence);
        assert_eq!(Startup::from_path(path).values, custom());

        let blocked = dir.0.join("blocked");
        let target = blocked.join("settings.json");
        let mut persistence = Persistence::start(
            Startup::from_path(target.clone()),
            &egui::Context::default(),
        );
        fs::write(&blocked, b"not a directory").unwrap();
        persistence.request(custom(), false);
        wait_for_save(&mut persistence);
        assert!(matches!(persistence.status, SaveStatus::Failed(_)));
        assert_eq!(fs::read(&blocked).unwrap(), b"not a directory");
        fs::remove_file(blocked).unwrap();
        persistence.request(custom(), false);
        wait_for_save(&mut persistence);
        assert_eq!(persistence.status, SaveStatus::Saved);
        assert_eq!(Startup::from_path(target).values, custom());
    }

    fn wait_for_save(persistence: &mut Persistence) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while persistence.status == SaveStatus::Saving {
            assert!(
                std::time::Instant::now() < deadline,
                "settings worker timed out"
            );
            thread::sleep(std::time::Duration::from_millis(5));
            persistence.poll();
        }
    }
}
