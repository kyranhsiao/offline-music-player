use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Config {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_directory: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_directory_relative: Option<String>,
    #[serde(default)]
    pub theme: Theme,
}

pub struct Storage {
    config_dir: PathBuf,
    portable_root: Option<PathBuf>,
}

impl Storage {
    pub fn resolve(exe_path: Option<PathBuf>, fallback_config_dir: PathBuf) -> Self {
        Self::resolve_with(
            exe_path.as_deref(),
            fallback_config_dir,
            cfg!(debug_assertions),
            writable,
        )
    }

    fn resolve_with(
        exe: Option<&Path>,
        fallback: PathBuf,
        debug: bool,
        can_write: impl FnOnce(&Path) -> bool,
    ) -> Self {
        if !debug && let Some(root) = exe.and_then(portable_root) {
            let data = root.join("data");
            if can_write(&data) {
                return Self {
                    config_dir: data,
                    portable_root: Some(root),
                };
            }
        }
        Self {
            config_dir: fallback,
            portable_root: None,
        }
    }

    pub fn load_config(&self) -> Config {
        ["config.json", "config.json.bak"]
            .into_iter()
            .find_map(|name| {
                serde_json::from_slice(&fs::read(self.config_dir.join(name)).ok()?).ok()
            })
            .unwrap_or_default()
    }
    #[cfg(test)]
    pub fn save_config(&self, config: &Config) -> io::Result<()> {
        self.save_config_atomic(config)
    }
    pub fn save_config_atomic(&self, config: &Config) -> io::Result<()> {
        self.save_with(config, |src, dest| fs::rename(src, dest))
    }
    fn save_with(
        &self,
        config: &Config,
        replace: impl FnOnce(&Path, &Path) -> io::Result<()>,
    ) -> io::Result<()> {
        fs::create_dir_all(&self.config_dir)?;
        let path = self.config_dir.join("config.json");
        write_with(&path, &serde_json::to_vec_pretty(config)?, |tmp, dest| {
            if let Ok(bytes) = fs::read(dest)
                && serde_json::from_slice::<Config>(&bytes).is_ok()
            {
                let _ = atomic_write(&self.config_dir.join("config.json.bak"), &bytes);
            }
            // Never delete the previous config to work around a Windows sharing violation.
            replace(tmp, dest)
        })
    }

    pub fn set_last_directory(&self, config: &mut Config, directory: &str) {
        config.last_directory_relative = self
            .portable_root
            .as_deref()
            .and_then(Path::to_str)
            .and_then(|root| relative_path(root, directory));
        config.last_directory = config
            .last_directory_relative
            .is_none()
            .then(|| clean_accessible_dir(directory));
    }

    pub fn resolve_last_directory(&self, config: &Config) -> Option<String> {
        let path = match (&self.portable_root, &config.last_directory_relative) {
            (Some(root), Some(rel)) => resolve_relative(root.to_str()?, rel)?,
            _ => config.last_directory.clone()?,
        };
        let dir = Path::new(&path);
        (dir.is_absolute() && dir.is_dir()).then(|| clean_accessible_dir(&path))
    }
}

pub fn atomic_write(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(dest, bytes, |tmp, dest| fs::rename(tmp, dest))
}
fn write_with(
    dest: &Path,
    bytes: &[u8],
    replace: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let dir = dest.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let tmp = dir.join(format!(".config.{:016x}.tmp", rand::random::<u64>()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (move || {
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()
    })()
    .and_then(|()| replace(&tmp, dest));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    #[cfg(unix)]
    if result.is_ok() {
        let _ = fs::File::open(dir).and_then(|f| f.sync_all());
    }
    result
}

pub enum ConfigEvent {
    Loaded {
        config: Config,
        last_directory: Option<String>,
        config_volume: String,
    },
    SaveFailed(Option<i32>),
}
#[derive(Default)]
struct Writes {
    desired: Option<Config>,
    saved: Option<Config>,
    faulted: bool,
    write_paused: bool,
    shutdown: bool,
    version: u64,
}
#[derive(Default)]
struct WorkerState {
    writes: Mutex<Writes>,
    wake: Condvar,
}
pub struct AsyncConfigStore(Arc<WorkerState>);
impl AsyncConfigStore {
    pub fn spawn(
        exe_path: Option<PathBuf>,
        fallback: PathBuf,
        on_event: impl Fn(ConfigEvent) + Send + 'static,
    ) -> Self {
        Self::spawn_with(
            move || Storage::resolve(exe_path, fallback),
            Storage::save_config_atomic,
            on_event,
        )
    }
    pub(crate) fn spawn_with(
        resolve: impl FnOnce() -> Storage + Send + 'static,
        write: impl Fn(&Storage, &Config) -> io::Result<()> + Send + 'static,
        on_event: impl Fn(ConfigEvent) + Send + 'static,
    ) -> Self {
        let state = Arc::new(WorkerState::default());
        let worker = state.clone();
        thread::spawn(move || {
            let storage = resolve();
            let config = storage.load_config();
            let last_directory = storage.resolve_last_directory(&config);
            let config_volume = crate::scheduler::volume_key(&storage.config_dir);
            worker.writes.lock().unwrap().saved = Some(config.clone());
            on_event(ConfigEvent::Loaded {
                config,
                last_directory,
                config_volume,
            });
            loop {
                let mut s = worker.writes.lock().unwrap();
                while !s.shutdown
                    && (s.faulted || s.write_paused || s.desired.is_none() || s.desired == s.saved)
                {
                    s = worker.wake.wait(s).unwrap();
                }
                if s.shutdown {
                    return;
                }
                let version = s.version;
                let (s, _) = worker
                    .wake
                    .wait_timeout_while(s, Duration::from_millis(60), |s| {
                        !s.shutdown && s.version == version && !s.faulted
                    })
                    .unwrap();
                if s.shutdown {
                    return;
                }
                if s.version != version || s.faulted || s.write_paused {
                    continue;
                }
                let desired = s.desired.clone().unwrap();
                drop(s);
                let mut portable = desired.clone();
                if let Some(dir) = &desired.last_directory {
                    storage.set_last_directory(&mut portable, dir);
                }
                let mut s = worker.writes.lock().unwrap();
                if s.faulted || s.version != version {
                    continue;
                }
                if s.saved.as_ref() == Some(&portable) {
                    s.saved = Some(desired);
                    continue;
                }
                drop(s);
                let result = write(&storage, &portable);
                let mut s = worker.writes.lock().unwrap();
                match result {
                    Ok(()) => s.saved = Some(desired),
                    Err(error) => {
                        s.write_paused = true;
                        drop(s);
                        on_event(ConfigEvent::SaveFailed(error.raw_os_error()));
                    }
                }
            }
        });
        Self(state)
    }
    pub fn save(&self, config: &Config) {
        let mut s = self.0.writes.lock().unwrap();
        if s.desired.as_ref() == Some(config) {
            return;
        }
        s.desired = Some(config.clone());
        s.version += 1;
        if !s.faulted && !s.write_paused && s.desired != s.saved {
            self.0.wake.notify_one();
        }
    }
    pub fn pause(&self) {
        self.set_faulted(true);
    }
    pub fn set_faulted(&self, paused: bool) {
        let mut s = self.0.writes.lock().unwrap();
        if s.faulted != paused {
            s.faulted = paused;
            self.0.wake.notify_one();
        }
    }
    pub fn resume(&self, clear_fault: bool) {
        let mut s = self.0.writes.lock().unwrap();
        s.write_paused = false;
        if clear_fault {
            s.faulted = false;
        }
        self.0.wake.notify_one();
    }
}
impl Drop for AsyncConfigStore {
    fn drop(&mut self) {
        self.0.writes.lock().unwrap().shutdown = true;
        self.0.wake.notify_one();
    }
}

// Only drive and UNC paths have a regular Win32 spelling.
pub(crate) fn clean_windows_path(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\") {
        if rest
            .get(..4)
            .is_some_and(|s| s.eq_ignore_ascii_case(r"UNC\"))
        {
            return format!(r"\\{}", &rest[4..]);
        }
        if matches!(rest.as_bytes(), [letter, b':', b'\\' | b'/', ..] | [letter, b':'] if letter.is_ascii_alphabetic())
        {
            return rest.to_owned();
        }
    }
    path.to_owned()
}

pub(crate) fn clean_accessible_dir(path: &str) -> String {
    let clean = clean_windows_path(path);
    // Refresh must still work when the directory needs extended-length syntax.
    #[cfg(windows)]
    if clean != path && !Path::new(&clean).is_dir() {
        return path.to_owned();
    }
    clean
}

fn writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let config = dir.join("config.json");
    if config.exists() {
        return fs::OpenOptions::new().write(true).open(config).is_ok();
    }
    let probe = dir.join(format!(".musicplayer-{:016x}.tmp", rand::random::<u64>()));
    match fs::File::create_new(&probe) {
        Ok(file) => {
            drop(file);
            fs::remove_file(probe).is_ok()
        }
        Err(_) => false,
    }
}

// Parse both path styles independently of the OS running the tests.
struct Location<'a> {
    drive: Option<&'a str>,
    parts: Vec<&'a str>,
}

impl<'a> Location<'a> {
    fn parse(path: &'a str) -> Option<Self> {
        let plain = path.strip_prefix(r"\\?\").unwrap_or(path);
        let (drive, tail) = match plain.as_bytes() {
            [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic() => {
                (Some(&plain[..2]), &plain[3..])
            }
            _ => (None, path.strip_prefix('/')?),
        };
        let mut result = Self {
            drive,
            parts: Vec::new(),
        };
        for part in tail.split(|c| c == '/' || (drive.is_some() && c == '\\')) {
            result.step(part);
        }
        Some(result)
    }

    fn mounted(&self) -> bool {
        self.drive.is_none() && self.parts.len() >= 2 && self.parts[0] == "Volumes"
    }

    fn step(&mut self, part: &'a str) {
        match part {
            "" | "." => {}
            ".." => {
                let floor = if self.mounted() { 2 } else { 0 };
                if self.parts.len() > floor {
                    self.parts.pop();
                }
            }
            _ => self.parts.push(part),
        }
    }

    fn render(&self) -> String {
        match self.drive {
            Some(drive) => format!(r"{drive}\{}", self.parts.join(r"\")),
            None => format!("/{}", self.parts.join("/")),
        }
    }
}

fn portable_root(exe: &Path) -> Option<PathBuf> {
    let mut location = Location::parse(exe.to_str()?)?;
    location.parts.pop()?;
    if location.drive.is_some() {
        let blocked = ["Program Files", "Program Files (x86)", "Windows"];
        if location
            .parts
            .iter()
            .any(|part| blocked.iter().any(|dir| part.eq_ignore_ascii_case(dir)))
        {
            return None;
        }
    } else {
        let parts = &mut location.parts;
        if parts.pop()? != "MacOS" || parts.pop()? != "Contents" || !parts.pop()?.ends_with(".app")
        {
            return None;
        }
        if *parts == ["Applications"]
            || parts.first() == Some(&"System")
            || parts.contains(&"AppTranslocation")
        {
            return None;
        }
    }
    Some(location.render().into())
}

fn relative_path(root: &str, directory: &str) -> Option<String> {
    let base = Location::parse(root)?;
    let target = Location::parse(directory)?;
    let windows = match (base.drive, target.drive) {
        (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => true,
        (None, None) => false,
        _ => return None,
    };
    let common = base
        .parts
        .iter()
        .zip(&target.parts)
        .take_while(|(a, b)| {
            if windows {
                a.eq_ignore_ascii_case(b)
            } else {
                a == b
            }
        })
        .count();
    if !windows && common != base.parts.len() && !(base.mounted() && common >= 2) {
        return None;
    }
    let mut parts = vec![".."; base.parts.len() - common];
    parts.extend_from_slice(&target.parts[common..]);
    Some(if parts.is_empty() {
        ".".into()
    } else {
        parts.join("/")
    })
}

fn resolve_relative(root: &str, relative: &str) -> Option<String> {
    let mut location = Location::parse(root)?;
    for part in relative.split('/') {
        if location.drive.is_some() && part.contains(['\\', ':']) {
            return None;
        }
        location.step(part);
    }
    Some(location.render())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(exe: &str) -> Storage {
        Storage::resolve_with(Some(Path::new(exe)), "host".into(), false, |_| true)
    }

    #[test]
    fn cleans_only_verbatim_drive_and_unc_paths() {
        for (path, expected) in [
            (
                r"\\?\E:\个人文档\桌面文件\test_music",
                r"E:\个人文档\桌面文件\test_music",
            ),
            (r"\\?\e:\Music", r"e:\Music"),
            (r"\\?\D:/Music", "D:/Music"),
            (r"\\?\E:", "E:"),
            (r"\\?\UNC\nas\Share\音乐", r"\\nas\Share\音乐"),
            (r"\\?\unc\nas\Share", r"\\nas\Share"),
        ] {
            assert_eq!(clean_windows_path(path), expected);
        }
        for path in [
            r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\Music",
            r"\\?\GLOBALROOT\Device\Music",
            r"\\?\设备\音乐",
            r"\\?\C:relative",
            r"E:\Music",
            "/Users/me/Music",
        ] {
            assert_eq!(clean_windows_path(path), path);
        }
    }

    // Synthetic Windows directories need no filesystem access on other hosts.
    #[cfg(not(windows))]
    #[test]
    fn stores_clean_drive_and_unc_directories() {
        let storage = Storage::resolve(None, "host".into());
        let mut config = Config::default();
        for (path, expected) in [
            (r"\\?\C:\Users\Me\Music", r"C:\Users\Me\Music"),
            (r"\\?\UNC\nas\Share\Music", r"\\nas\Share\Music"),
        ] {
            storage.set_last_directory(&mut config, path);
            assert_eq!(config.last_directory.as_deref(), Some(expected));
        }
    }

    #[cfg(windows)]
    #[test]
    fn cleans_accessible_directories_and_preserves_inaccessible_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let raw = root.to_str().unwrap();
        let storage = Storage::resolve(None, tmp.path().into());
        let mut config = Config {
            last_directory: Some(raw.into()),
            ..Config::default()
        };
        let clean = clean_windows_path(raw);
        assert_eq!(
            storage.resolve_last_directory(&config).as_ref(),
            Some(&clean)
        );
        storage.set_last_directory(&mut config, raw);
        assert_eq!(config.last_directory.as_ref(), Some(&clean));
        let missing = root.join("missing");
        let path = missing.to_str().unwrap();
        storage.set_last_directory(&mut config, path);
        assert_eq!(config.last_directory.as_deref(), Some(path));
    }

    #[test]
    fn mac_bundle_uses_data_beside_the_app() {
        let storage =
            resolve("/Volumes/MyDisk/MusicPlayer/MusicPlayer.app/Contents/MacOS/musicplayer");
        assert_eq!(
            storage.portable_root.as_deref(),
            Some(Path::new("/Volumes/MyDisk/MusicPlayer"))
        );
        assert_eq!(
            storage.config_dir,
            Path::new("/Volumes/MyDisk/MusicPlayer/data")
        );
    }

    #[test]
    fn windows_uses_executable_parent() {
        let storage = resolve(r"E:\MusicPlayer\MusicPlayer.exe");
        let root = Path::new(r"E:\MusicPlayer");
        assert_eq!(storage.portable_root.as_deref(), Some(root));
        assert_eq!(storage.config_dir, root.join("data"));
        assert_eq!(
            resolve(r"E:\MusicPlayer.exe").portable_root,
            Some(PathBuf::from(r"E:\"))
        );
    }

    #[test]
    fn skips_protected_locations_and_debug_builds_before_probing() {
        for (exe, debug) in [
            (None, false),
            (Some("/Users/me/target/release/musicplayer"), false),
            (
                Some("/Applications/MusicPlayer.app/Contents/MacOS/musicplayer"),
                false,
            ),
            (
                Some("/System/Applications/MusicPlayer.app/Contents/MacOS/musicplayer"),
                false,
            ),
            (
                Some(
                    "/private/var/x/AppTranslocation/id/d/MusicPlayer.app/Contents/MacOS/musicplayer",
                ),
                false,
            ),
            (Some(r"C:\PROGRAM files\MusicPlayer\MusicPlayer.exe"), false),
            (Some(r"\\?\C:\Program Files (x86)\MusicPlayer.exe"), false),
            (Some(r"C:\windows\System32\MusicPlayer.exe"), false),
            (Some(r"E:\target\debug\musicplayer.exe"), true),
            (Some("/Volumes/USB/App.app/Contents/MacOS/app"), true),
        ] {
            let storage = Storage::resolve_with(exe.map(Path::new), "host".into(), debug, |_| {
                panic!("unexpected probe for {exe:?}")
            });
            assert_eq!(storage.config_dir, Path::new("host"));
            assert_eq!(storage.portable_root, None);
        }
    }

    #[test]
    fn read_only_drive_falls_back_to_host() {
        let storage = Storage::resolve_with(
            Some(Path::new(
                "/Volumes/USB/MusicPlayer/App.app/Contents/MacOS/app",
            )),
            "host".into(),
            false,
            |dir| {
                assert_eq!(dir, Path::new("/Volumes/USB/MusicPlayer/data"));
                false
            },
        );
        assert_eq!(storage.config_dir, Path::new("host"));
        assert_eq!(storage.portable_root, None);
    }

    #[test]
    fn write_probe_leaves_no_file_and_preserves_existing_config() {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        assert!(writable(&data));
        assert_eq!(fs::read_dir(&data).unwrap().count(), 0);
        let file = data.join("config.json");
        fs::write(&file, "{}").unwrap();
        assert!(writable(&data));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{}");
        assert!(!writable(&file));
    }

    #[test]
    fn sibling_music_moves_between_macs_and_windows() {
        for (root, directory) in [
            ("/Volumes/Disk/MusicPlayer", "/Volumes/Disk/音乐/无损"),
            (r"E:\MusicPlayer", r"E:\音乐\无损"),
            (r"E:\MusicPlayer", r"\\?\e:\音乐\无损"),
            (r"\\?\E:\MusicPlayer", "e:/音乐/无损"),
        ] {
            let rel = relative_path(root, directory).unwrap();
            assert_eq!(rel, "../音乐/无损");
            assert_eq!(
                resolve_relative(r"F:\MusicPlayer", &rel).as_deref(),
                Some(r"F:\音乐\无损")
            );
            assert_eq!(
                resolve_relative("/Volumes/New/MusicPlayer", &rel).as_deref(),
                Some("/Volumes/New/音乐/无损")
            );
        }
    }

    #[test]
    fn normalizes_shared_ancestors_and_clamps_to_volume() {
        assert_eq!(
            relative_path(
                "/Volumes/Disk/Apps/MusicPlayer",
                "/Volumes/Disk/Downloads/fish/wav"
            )
            .as_deref(),
            Some("../../Downloads/fish/wav")
        );
        assert_eq!(
            relative_path(r"E:\Apps\MusicPlayer", r"e:\apps\Music\.\live\..\wav").as_deref(),
            Some("../Music/wav")
        );
        assert_eq!(
            resolve_relative("/Volumes/USB/MusicPlayer", ".//../../../音乐").as_deref(),
            Some("/Volumes/USB/音乐")
        );
        assert_eq!(
            resolve_relative(r"G:\MusicPlayer", "./../..//Downloads/fish/wav").as_deref(),
            Some(r"G:\Downloads\fish\wav")
        );
        assert_eq!(resolve_relative(r"G:\MusicPlayer", r"../C:\Users"), None);
        assert_eq!(resolve_relative(r"G:\MusicPlayer", r"..\..\Music"), None);
    }

    #[test]
    fn local_portable_folder_only_relativizes_descendants() {
        let root = "/Users/me/MusicPlayer";
        assert_eq!(relative_path(root, root).as_deref(), Some("."));
        assert_eq!(
            relative_path(root, "/Users/me/MusicPlayer/Music").as_deref(),
            Some("Music")
        );
        assert_eq!(relative_path(root, "/Users/me/MusicPlayer2"), None);
        assert_eq!(relative_path(root, "/Users/me/Music"), None);
    }

    #[test]
    fn different_volumes_store_absolute_paths() {
        for (root, directory) in [
            ("/Volumes/USB/MusicPlayer", "/Volumes/USB2/音乐"),
            ("/Volumes/USB/MusicPlayer", "/Users/me/Music"),
            (r"E:\MusicPlayer", r"C:\Users\Me\Music"),
            (r"E:\MusicPlayer", "/Volumes/USB/音乐"),
        ] {
            let storage = Storage {
                config_dir: "unused".into(),
                portable_root: Some(root.into()),
            };
            let mut config = Config::default();
            storage.set_last_directory(&mut config, root);
            assert_eq!(config.last_directory_relative.as_deref(), Some("."));
            storage.set_last_directory(&mut config, directory);
            assert_eq!(config.last_directory.as_deref(), Some(directory));
            assert_eq!(config.last_directory_relative, None);
        }
    }

    #[test]
    fn portable_theme_and_directory_survive_a_move_and_independent_updates() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("MusicPlayer");
        let music = root.join("音乐");
        fs::create_dir_all(&music).unwrap();
        let mut storage = Storage {
            config_dir: root.join("data"),
            portable_root: Some(root.clone()),
        };
        let mut config = Config {
            theme: Theme::Dark,
            last_directory: Some("old".into()),
            ..Config::default()
        };
        storage.set_last_directory(&mut config, music.to_str().unwrap());
        storage.save_config(&config).unwrap();
        let mut saved = storage.load_config();
        assert_eq!(saved.theme, Theme::Dark);
        assert_eq!(saved.last_directory, None);
        assert_eq!(saved.last_directory_relative.as_deref(), Some("音乐"));
        saved.theme = Theme::Light;
        storage.save_config(&saved).unwrap();
        let moved = tmp.path().join("Moved");
        fs::rename(root, &moved).unwrap();
        storage.config_dir = moved.join("data");
        storage.portable_root = Some(moved.clone());
        let loaded = storage.load_config();
        assert_eq!(loaded, saved);
        assert_eq!(
            storage.resolve_last_directory(&loaded).as_deref(),
            moved.join("音乐").to_str()
        );
        fs::rename(moved.join("音乐"), moved.join("renamed")).unwrap();
        assert_eq!(storage.resolve_last_directory(&loaded), None);
    }

    #[test]
    fn legacy_and_host_config_restore_only_existing_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let storage = Storage::resolve(None, tmp.path().to_path_buf());
        assert_eq!(storage.load_config(), Config::default());
        let file = tmp.path().join("config.json");
        fs::write(&file, "not JSON").unwrap();
        assert_eq!(storage.load_config(), Config::default());

        let path = tmp.path().to_str().unwrap();
        let legacy = serde_json::json!({"last_directory": path});
        fs::write(&file, legacy.to_string()).unwrap();
        let mut config = storage.load_config();
        assert_eq!(config.theme, Theme::System);
        assert_eq!(
            storage.resolve_last_directory(&config).as_deref(),
            Some(path)
        );
        config.theme = Theme::Dark;
        storage.save_config(&config).unwrap();
        assert_eq!(storage.load_config(), config);
        assert_eq!(
            serde_json::to_value(&config).unwrap(),
            serde_json::json!({"last_directory": path, "theme": "dark"})
        );
        for missing in [tmp.path().join("missing"), file] {
            storage.set_last_directory(&mut config, missing.to_str().unwrap());
            assert_eq!(config.last_directory_relative, None);
            assert_eq!(storage.resolve_last_directory(&config), None);
            assert_eq!(config.theme, Theme::Dark);
        }
    }
}

#[cfg(test)]
mod resilience_tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    };
    const WAIT: Duration = Duration::from_secs(3);
    fn storage(root: &Path) -> Storage {
        Storage {
            config_dir: root.into(),
            portable_root: None,
        }
    }
    #[test]
    fn interrupted_write_backup_and_replace_failure() {
        let root = tempfile::tempdir().unwrap();
        let db = storage(root.path());
        let primary = root.path().join("config.json");
        let backup = root.path().join("config.json.bak");
        let dark = Config {
            theme: Theme::Dark,
            ..Default::default()
        };
        let light = Config {
            theme: Theme::Light,
            ..Default::default()
        };
        fs::write(root.path().join(".config.abcd.tmp"), b"{").unwrap();
        db.save_config_atomic(&dark).unwrap();
        db.save_config_atomic(&light).unwrap();
        assert_eq!(db.load_config(), light);
        fs::write(&primary, b"{").unwrap();
        assert_eq!(db.load_config(), dark);
        db.save_config_atomic(&light).unwrap();
        assert_eq!(
            serde_json::from_slice::<Config>(&fs::read(&backup).unwrap()).unwrap(),
            dark
        );
        let before = fs::read(&primary).unwrap();
        let result = db.save_with(&dark, |tmp, _| {
            assert_eq!(
                serde_json::from_slice::<Config>(&fs::read(tmp).unwrap()).unwrap(),
                dark
            );
            Err(io::ErrorKind::PermissionDenied.into())
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(primary).unwrap(), before);
        assert_eq!(
            serde_json::from_slice::<Config>(&fs::read(backup).unwrap()).unwrap(),
            light
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
    }
    #[test]
    fn failed_store_pauses_and_coalesces_until_explicit_recovery() {
        let root = tempfile::tempdir().unwrap();
        let db = storage(root.path());
        let attempts = Arc::new(AtomicUsize::new(0));
        let count = attempts.clone();
        let (tx, events) = mpsc::channel();
        let (written, saved) = mpsc::channel();
        let store = AsyncConfigStore::spawn_with(
            move || db,
            move |_, cfg| {
                if count.fetch_add(1, Ordering::Relaxed) == 0 {
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                written.send(cfg.clone()).unwrap();
                Ok(())
            },
            move |e| tx.send(e).unwrap(),
        );
        assert!(matches!(
            events.recv_timeout(WAIT),
            Ok(ConfigEvent::Loaded { .. })
        ));
        let mut config = Config {
            theme: Theme::Dark,
            ..Default::default()
        };
        store.save(&config);
        assert!(matches!(
            events.recv_timeout(WAIT),
            Ok(ConfigEvent::SaveFailed(_))
        ));
        for i in 0..100 {
            config.last_directory = Some(i.to_string());
            store.save(&config);
        }
        assert!(events.recv_timeout(Duration::from_millis(100)).is_err());
        assert_eq!(attempts.load(Ordering::Relaxed), 1);
        store.pause();
        store.resume(false);
        assert!(saved.recv_timeout(Duration::from_millis(100)).is_err());
        store.resume(true);
        assert_eq!(saved.recv_timeout(WAIT).unwrap(), config);
        store.save(&config);
        assert!(saved.recv_timeout(Duration::from_millis(100)).is_err());
        assert_eq!(attempts.load(Ordering::Relaxed), 2);
    }
}
