//! Fortibyte: installing, updating and removing the suite's apps in the suite folder beside the
//! launcher, from the version catalog ([`artcraft_launcher_core::fortibyte`]).
//!
//! The suite folder holds the launcher and one folder per app, `<id>/`, with the app's program,
//! its `.fortibyte-app` marker (the app's name) and `fortibyte-app.json` (its version). An install
//! or update downloads the app's archive for this system, checks its size and SHA-256 against the
//! catalog, unpacks it into a fresh folder inside the suite folder (refusing links, unsafe paths
//! and anything outside `<id>/`), checks that it holds that app at the announced version, and only
//! then puts it in place of the old folder, which is kept until the new one is there. Nothing is
//! ever installed over a newer version, over a folder that isn't the app's, over a running app, or
//! into a folder this account can't write: the launcher never asks for administrator rights.
//!
//! The original launcher's installers (MSI, DMG, AppImage, notarization checks) are not used.

use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use artcraft_launcher_core::fortibyte::{self, Catalog, Change, Downloads};
use artcraft_launcher_core::protocol::{CANCELLED, INSTALL_CANCELLED, JobPhase, LatestRelease, PAUSED};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::{CraftApp, Installed, Platform, version};

use crate::http::Http;

/// The development override of the catalog's address: `http://127.0.0.1:<port>/…` or the path of a
/// file on this computer. Nothing else is accepted, so it can't point the launcher at another host.
pub const DEV_CATALOG_ENV: &str = "FORTIBYTE_CATALOG_URL";
/// Automatic checks read the catalog at most this often (seconds); the launcher reads it once when
/// it starts, and whenever the person asks.
pub const CHECK_EVERY: i64 = 6 * 60 * 60;

/// The most entries and unpacked bytes an archive may have.
const MAX_ENTRIES: usize = 20_000;
const MAX_UNPACKED: u64 = 4 << 30;

/// The suite folder: the launcher's own folder on Windows and Linux; on macOS the folder that holds
/// `Fortibyte Studio.app`.
pub fn suite_dir() -> Option<PathBuf> {
    suite_dir_of(&std::env::current_exe().ok()?)
}

/// [`suite_dir`] for the program at `exe`.
pub fn suite_dir_of(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir.file_name().is_some_and(|n| n == "MacOS")
        && let Some(contents) = dir.parent().filter(|c| c.file_name().is_some_and(|n| n == "Contents"))
        && let Some(bundle) = contents.parent().filter(|b| b.extension().is_some_and(|e| e == "app"))
    {
        return bundle.parent().map(Path::to_path_buf);
    }
    Some(dir.to_path_buf())
}

/// The app's program in its folder: `<id>.exe` in the Windows archives, `<id>` elsewhere.
fn exe_name(app: &CraftApp, key: &str) -> String {
    if key.starts_with("windows") { format!("{}.exe", app.id) } else { app.id.to_string() }
}

/// The catalog key of the system this launcher runs on.
fn this_key() -> &'static str {
    if cfg!(windows) {
        "windows-x64"
    } else if cfg!(target_os = "macos") {
        "macos-arm64"
    } else {
        "linux-x64"
    }
}

/// Where the catalog is read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogSource {
    /// [`fortibyte::CATALOG_URL`].
    Published,
    /// A development catalog served on this computer.
    Loopback(String),
    /// A development catalog file on this computer.
    File(PathBuf),
}

impl CatalogSource {
    /// From the value of [`DEV_CATALOG_ENV`]: unset or empty is the published catalog.
    pub fn from_setting(value: Option<&str>) -> Result<Self, String> {
        let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else { return Ok(Self::Published) };
        if let Some(rest) = value.strip_prefix("http://127.0.0.1:") {
            let ok = rest.split_once('/').is_some_and(|(port, path)| {
                port.parse::<u16>().is_ok_and(|p| p > 0)
                    && !path.is_empty()
                    && path.split('/').all(|s| !s.is_empty() && s != ".." && s != "." && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')))
            });
            return if ok { Ok(Self::Loopback(value.to_string())) } else { Err(format!("{DEV_CATALOG_ENV} isn't a plain http://127.0.0.1:<port>/… address")) };
        }
        let path = PathBuf::from(value);
        if path.is_absolute() && path.is_file() {
            return Ok(Self::File(path));
        }
        Err(format!("{DEV_CATALOG_ENV} must be http://127.0.0.1:<port>/… or the full path of a file on this computer"))
    }

    fn downloads(&self) -> Downloads {
        if *self == Self::Published { Downloads::Published } else { Downloads::Loopback }
    }

    /// Reads the catalog.
    fn read(&self, http: Option<&Http>) -> Result<Catalog, String> {
        let bytes = match self {
            Self::File(path) => {
                use std::io::Read;
                let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
                let mut bytes = Vec::new();
                file.take(fortibyte::MAX_CATALOG_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                bytes
            }
            Self::Published | Self::Loopback(_) => {
                let url = match self {
                    Self::Loopback(url) => url.as_str(),
                    _ => fortibyte::CATALOG_URL,
                };
                let http = http.ok_or("there is no network connection here")?;
                http.get_fortibyte_catalog(url, fortibyte::MAX_CATALOG_BYTES)?.ok_or("The version list isn't published yet.")?
            }
        };
        Catalog::parse(&bytes, self.downloads())
    }
}

/// What a check found.
#[derive(Clone, Debug)]
pub enum Answer {
    /// Settings › Check for updates is off: nothing was read.
    Off,
    Catalog(Arc<Catalog>),
    Failed(String),
}

impl Answer {
    /// What to tell the UI about `app` on `platform`.
    pub fn latest(&self, app: &CraftApp, platform: Option<Platform>) -> LatestRelease {
        match self {
            Self::Off => LatestRelease::Failed(fortibyte::CHECKS_OFF.into()),
            Self::Failed(why) => LatestRelease::Failed(why.clone()),
            Self::Catalog(catalog) => match catalog.app(app.id) {
                // The catalog may not rename an app: an entry under another name is ignored.
                Some(entry) if entry.name == app.name => LatestRelease::Found(entry.release(platform)),
                Some(entry) => {
                    log::warn!("the version list calls {} {:?}, not {:?}: ignored", app.id, entry.name, app.name);
                    LatestRelease::None
                }
                None => LatestRelease::None,
            },
        }
    }

    /// The newer Fortibyte Studio the catalog announces to a launcher at `current` (this one's
    /// version), with its release page. Nothing while Check for updates is off or without a catalog.
    pub fn launcher_update(&self, current: &str) -> Option<fortibyte::LauncherRelease> {
        let Self::Catalog(catalog) = self else { return None };
        let current = version::Version::parse(current).ok()?;
        fortibyte::launcher_update(catalog, &current).cloned()
    }
}

#[derive(Default)]
struct Inner {
    off: bool,
    /// What `update-check.json` was last made to say.
    written: Option<bool>,
    catalog: Option<Arc<Catalog>>,
    failure: Option<String>,
    /// When the catalog was last read (Unix seconds), successfully or not.
    attempted_at: Option<i64>,
    http: Option<Http>,
}

/// The version catalog as this launcher knows it, and the Check for updates switch.
pub struct State {
    inner: Mutex<Inner>,
    /// Whether the catalog may be read over the network (never in unit tests).
    network: bool,
    /// A fixed source instead of [`DEV_CATALOG_ENV`] (tests).
    source: Option<CatalogSource>,
    /// The file the apps read to know whether they may look for updates.
    update_check_file: Option<PathBuf>,
}

impl Default for State {
    fn default() -> Self {
        if cfg!(test) {
            Self::fixed(None, None)
        } else {
            Self { inner: Mutex::default(), network: true, source: None, update_check_file: update_check_path() }
        }
    }
}

impl State {
    /// A state that reads only `source`, and writes the apps' switch file only to `update_check_file`.
    pub fn fixed(source: Option<CatalogSource>, update_check_file: Option<PathBuf>) -> Self {
        let network = matches!(source, Some(CatalogSource::Loopback(_)));
        Self { inner: Mutex::default(), network, source, update_check_file }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The last catalog read, unless checks are off.
    pub fn known(&self) -> Answer {
        let inner = self.lock();
        match &inner.catalog {
            _ if inner.off => Answer::Off,
            Some(catalog) => Answer::Catalog(catalog.clone()),
            None => Answer::Failed(inner.failure.clone().unwrap_or_else(|| "The version list couldn't be read: no answer yet".into())),
        }
    }

    pub fn is_off(&self) -> bool {
        self.lock().off
    }

    /// The connection downloads use; `None` where the network isn't used (unit tests).
    pub fn http(&self) -> Option<Http> {
        let mut inner = self.lock();
        if self.network && inner.http.is_none() {
            match Http::new() {
                Ok(http) => inner.http = Some(http),
                Err(e) => log::warn!("no network client: {e}"),
            }
        }
        inner.http.clone()
    }

    /// Turns checks off or on, and writes what the apps read. Returns whether that changed.
    pub fn set_off(&self, off: bool) -> bool {
        let mut inner = self.lock();
        let changed = inner.off != off;
        inner.off = off;
        if inner.written != Some(!off)
            && let Some(path) = &self.update_check_file
        {
            match write_update_check(path, !off) {
                Ok(()) => inner.written = Some(!off),
                Err(e) => log::warn!("couldn't write {}: {e}", path.display()),
            }
        }
        changed
    }

    /// The catalog: read again when `force`, the first time, or [`CHECK_EVERY`] after the last
    /// read; otherwise what the last read found. A failed read keeps an earlier catalog.
    pub fn answer(&self, force: bool, now: i64) -> Answer {
        let (http, source) = {
            let mut inner = self.lock();
            if inner.off {
                return Answer::Off;
            }
            let due = force || inner.attempted_at.is_none_or(|at| now < at || now - at >= CHECK_EVERY);
            if !due {
                return match (&inner.catalog, &inner.failure) {
                    (Some(catalog), _) => Answer::Catalog(catalog.clone()),
                    (None, Some(why)) => Answer::Failed(why.clone()),
                    (None, None) => Answer::Failed("The version list couldn't be read: no answer yet".into()),
                };
            }
            inner.attempted_at = Some(now);
            let source = match &self.source {
                Some(source) => Ok(source.clone()),
                None => CatalogSource::from_setting(std::env::var(DEV_CATALOG_ENV).ok().as_deref()),
            };
            if self.network && inner.http.is_none() {
                match Http::new() {
                    Ok(http) => inner.http = Some(http),
                    Err(e) => log::warn!("no network client: {e}"),
                }
            }
            (inner.http.clone(), source)
        };
        let read = source.and_then(|source| {
            if source != CatalogSource::Published {
                log::warn!("reading the development version list {source:?}");
            }
            source.read(http.as_ref())
        });
        let mut inner = self.lock();
        match read {
            Ok(catalog) => {
                let catalog = Arc::new(catalog);
                inner.catalog = Some(catalog.clone());
                inner.failure = None;
                Answer::Catalog(catalog)
            }
            Err(e) => {
                let why = if e.starts_with("The version list") { e } else { format!("The version list couldn't be read: {e}") };
                log::warn!("{why}");
                inner.failure = Some(why.clone());
                match &inner.catalog {
                    Some(catalog) => Answer::Catalog(catalog.clone()),
                    None => Answer::Failed(why),
                }
            }
        }
    }
}

/// `Fortibyte/update-check.json` in this account's configuration folder (`%APPDATA%`,
/// `$XDG_CONFIG_HOME` or `~/.config`, `~/Library/Application Support`).
pub fn update_check_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("Fortibyte").join("update-check.json"))
}

/// Writes `{"enabled": true|false}` to `path`, through a temporary file renamed into place.
pub fn write_update_check(path: &Path, enabled: bool) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().ok_or_else(|| std::io::Error::other("no parent folder"))?;
    std::fs::create_dir_all(dir)?;
    let mut temp = tempfile::Builder::new().prefix(".update-check-").tempfile_in(dir)?;
    temp.write_all(format!("{{\"enabled\": {enabled}}}\n").as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// The app's folder in the suite.
fn app_dir(app: &CraftApp, suite: &Path) -> PathBuf {
    suite.join(app.id)
}

/// Whether `dir` is a real folder (not a link) whose `.fortibyte-app` names `app`.
fn is_app_folder(app: &CraftApp, dir: &Path) -> bool {
    std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir() && !is_link(&meta)) && read_small(&dir.join(".fortibyte-app"), 256).is_some_and(|name| name.trim() == app.name)
}

/// A small text file, when it is a regular file of at most `max` bytes.
pub(crate) fn read_small(path: &Path, max: u64) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || is_link(&meta) || meta.len() > max {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_type().is_symlink() || meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

/// What `fortibyte-app.json` says about the app in `dir`.
#[derive(serde::Deserialize)]
struct AppInfo {
    id: String,
    nome: String,
    versione: String,
    #[serde(default)]
    dimensione_exe: Option<u64>,
}

fn app_info(app: &CraftApp, dir: &Path) -> Option<AppInfo> {
    let info: AppInfo = serde_json::from_str(&read_small(&dir.join("fortibyte-app.json"), 16_384)?).ok()?;
    (info.id == app.id && info.nome == app.name).then_some(info)
}

/// The version of the app installed in `<suite>/<id>`, as its `fortibyte-app.json` says.
pub fn installed_version(app: &CraftApp, suite: &Path) -> Option<version::Version> {
    let dir = app_dir(app, suite);
    if !is_app_folder(app, &dir) {
        return None;
    }
    version::parse(&app_info(app, &dir)?.versione)
}

/// Whether this account can create files in `dir`.
pub(crate) fn writable(dir: &Path) -> bool {
    std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir() && !is_link(&meta)) && crate::install::write_probe(dir).is_ok()
}

pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Whether installing `release` over the copy `existing` would go ahead here
/// ([`Event::Installable`](artcraft_launcher_core::protocol::Event::Installable)), for a release
/// of the version catalog; `None` for any other release.
pub fn installable(app: &CraftApp, release: &Release, existing: &Installed, platform: Option<Platform>) -> Option<bool> {
    if !fortibyte::is_catalog_release(release) {
        return None;
    }
    let (Some(platform), Some(suite)) = (platform, suite_dir()) else { return Some(false) };
    Some(installable_in(app, release, existing, platform, &suite))
}

fn installable_in(app: &CraftApp, release: &Release, existing: &Installed, platform: Platform, suite: &Path) -> bool {
    let (Some(_), Some(offered), Some(key)) = (fortibyte::platform_asset(release, platform), release.version.as_ref(), fortibyte::platform_key(platform))
    else {
        return false;
    };
    let dir = app_dir(app, suite);
    // Only the copy in the suite folder is updated from here.
    same_file(Path::new(&existing.location), &dir.join(exe_name(app, key)))
        && is_app_folder(app, &dir)
        && writable(suite)
        && fortibyte::change(installed_version(app, suite).as_ref(), offered) != Change::Downgrade
}

/// An install or update of one app.
pub struct Job<'a> {
    pub app: &'a CraftApp,
    /// The release the catalog offers.
    pub release: &'a Release,
    pub platform: Platform,
    pub suite: &'a Path,
    /// Where downloads are kept until they are installed.
    pub downloads: &'a Path,
    /// For an update while the app is open: called between looks at whether it still is, and
    /// returns an error once the update is called off. `None` refuses to update an open app.
    pub wait: Option<&'a dyn Fn() -> Result<(), String>>,
}

/// What an archive may hold at its top: folders, with anything in them, and files.
#[derive(Clone, Copy)]
pub(crate) struct Layout<'a> {
    pub folders: &'a [&'a str],
    pub files: &'a [&'a str],
}

/// Why an archive wasn't unpacked.
#[derive(Debug, PartialEq, Eq)]
pub enum ArchiveError {
    /// Something outside the app's folder.
    Outside,
    /// A link, an unsafe or duplicate path, or something that isn't a file or a folder.
    Unsafe,
    /// Too many entries or bytes.
    TooBig,
    Unreadable(String),
}

impl ArchiveError {
    /// The message for the archive of `name`, whose folder is `folder`.
    pub(crate) fn message(&self, name: &str, folder: &str) -> String {
        match self {
            Self::Outside => format!("The archive of {name} has something outside its {folder} folder, so it wasn't installed."),
            Self::Unsafe => format!("The archive of {name} has a link or an unsafe path, so it wasn't installed."),
            Self::TooBig => format!("The archive of {name} is too large or has too many files, so it wasn't installed."),
            Self::Unreadable(why) => format!("The archive of {name} couldn't be read ({why}), so it wasn't installed."),
        }
    }
}

/// Installs or updates `job.app` in the suite folder. `fetch` downloads an asset to a path,
/// checking it against its size and SHA-256; `running` says whether the program at a path is
/// running; `phase` hears what the job is doing. An update of an open app is downloaded, then waits
/// until the app is closed ([`Job::wait`]). Returns the message to show.
pub fn install(job: &Job<'_>, fetch: &dyn Fn(&Asset, &Path) -> Result<(), String>, running: &dyn Fn(&Path) -> bool, phase: &dyn Fn(JobPhase)) -> Result<String, String> {
    let app = job.app;
    let not_offered = || format!("{} isn't offered for this system in the version list.", app.name);
    let key = fortibyte::platform_key(job.platform).ok_or_else(not_offered)?;
    let asset = fortibyte::platform_asset(job.release, job.platform).ok_or_else(not_offered)?;
    let offered = job.release.version.as_ref().ok_or_else(not_offered)?;
    let sha256 = asset.sha256.as_deref().ok_or_else(not_offered)?;
    // Checked when the catalog was read; again here, where it is used.
    if !fortibyte::archive_name_fits(&asset.name, offered, key)
        || !(1..=fortibyte::MAX_ARCHIVE_BYTES).contains(&asset.size)
        || !fortibyte::download_allowed(&asset.url, Downloads::Loopback)
    {
        return Err(not_offered());
    }
    if !job.suite.is_absolute() || !writable(job.suite) {
        return Err(format!(
            "Fortibyte Studio can't write to {}, so it can't install apps there. Move the suite to a folder of yours.",
            job.suite.display()
        ));
    }
    let target = app_dir(app, job.suite);
    let exe = target.join(exe_name(app, key));
    let update = std::fs::symlink_metadata(&target).is_ok();
    if update {
        if !is_app_folder(app, &target) {
            return Err(format!("{} already exists and wasn't installed by Fortibyte Studio", target.display()));
        }
        let installed = installed_version(app, job.suite);
        if fortibyte::change(installed.as_ref(), offered) == Change::Downgrade {
            let installed = installed.map(|v| v.to_string()).unwrap_or_default();
            return Err(format!("The version list offers {} {offered}, older than the installed {installed}: nothing was changed.", app.name));
        }
        if job.wait.is_none() && running(&exe) {
            return Err(format!("{} is running. Quit it, then try again.", app.name));
        }
    }

    let file = download(app.name, asset, sha256, job.downloads, fetch, phase)?;
    let closed = || -> Result<(), String> {
        let mut told = false;
        while update && running(&exe) {
            let Some(wait) = job.wait else {
                return Err(format!("{} is running. Quit it, then try again.", app.name));
            };
            if !told {
                told = true;
                phase(JobPhase::AppOpen);
            }
            wait().map_err(|e| if e == CANCELLED { INSTALL_CANCELLED.to_string() } else { e })?;
        }
        Ok(())
    };
    closed()?;

    phase(JobPhase::Installing);
    let staging = tempfile::Builder::new()
        .prefix(".fortibyte-install-")
        .tempdir_in(job.suite)
        .map_err(|e| format!("Couldn't prepare the installation of {}: {e}", app.name))?;
    extract(key, &file, staging.path(), &Layout { folders: &[app.id], files: &[] }).map_err(|e| e.message(app.name, app.id))?;
    let staged = staging.path().join(app.id);
    check_unpacked(app, key, offered, staging.path()).map_err(|why| {
        log::warn!("{}: the archive doesn't hold the app: {why}", app.id);
        format!("The archive of {} doesn't hold version {offered} of the app, so it wasn't installed.", app.name)
    })?;
    closed()?;
    phase(JobPhase::Installing);
    // Windows lets go of a program's folder a moment after the program has quit.
    let mut tries = if cfg!(windows) && update && job.wait.is_some() { 10 } else { 1 };
    loop {
        tries -= 1;
        match crate::install::swap_into_place(&staged, &target) {
            Ok(()) => break,
            Err(_) if tries > 0 && staged.is_dir() && target.is_dir() => std::thread::sleep(std::time::Duration::from_millis(300)),
            Err(e) => return Err(format!("Couldn't put the new {} in place: {e}", app.name)),
        }
    }
    drop(staging);
    let _ = std::fs::remove_file(&file);
    log::info!("{} {offered} installed in {}", app.id, target.display());
    Ok(if update { format!("{} updated to {offered}", app.name) } else { format!("{} installed: {offered}", app.name) })
}

/// Downloads `asset`, the archive of `name`, to `downloads` and checks its size and `sha256` there.
/// Returns the file.
pub(crate) fn download(
    name: &str,
    asset: &Asset,
    sha256: &str,
    downloads: &Path,
    fetch: &dyn Fn(&Asset, &Path) -> Result<(), String>,
    phase: &dyn Fn(JobPhase),
) -> Result<PathBuf, String> {
    phase(JobPhase::Downloading { done: 0, total: asset.size });
    let file = downloads.join(&asset.name);
    fetch(asset, &file).map_err(|e| if e == PAUSED || e == CANCELLED || artcraft_launcher_core::protocol::is_paused(&e) { e } else { format!("Couldn't download {name}: {e}") })?;
    phase(JobPhase::Verifying);
    let size = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    if size != asset.size || crate::http::sha256_file(&file).ok().as_deref() != Some(sha256) {
        let _ = std::fs::remove_file(&file);
        return Err(format!("The download of {name} doesn't match the size or SHA-256 in the version list, so it wasn't installed."));
    }
    Ok(file)
}

/// Removes `<suite>/<id>` when it is the app's folder and the app isn't running.
pub fn uninstall(app: &CraftApp, suite: &Path, running: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let target = app_dir(app, suite);
    if std::fs::symlink_metadata(&target).is_err() {
        return Err(format!("{} isn't in the suite folder, so there is nothing to remove.", app.name));
    }
    if !is_app_folder(app, &target) {
        return Err(format!("{} isn't a folder of {}, so it wasn't removed.", target.display(), app.name));
    }
    if running(&target.join(exe_name(app, this_key()))) {
        return Err(format!("{} is running. Quit it, then try again.", app.name));
    }
    // Moved aside first, in one step: a program still open keeps Windows from moving its folder.
    let bin = tempfile::Builder::new()
        .prefix(".fortibyte-remove-")
        .tempdir_in(suite)
        .map_err(|e| format!("Couldn't remove {} ({e}). Quit it if it is open, then try again.", app.name))?;
    std::fs::rename(&target, bin.path().join(app.id)).map_err(|e| format!("Couldn't remove {} ({e}). Quit it if it is open, then try again.", app.name))?;
    if let Err(e) = std::fs::remove_dir_all(bin.path()) {
        log::warn!("{}: couldn't delete the removed folder {} ({e})", app.id, bin.path().display());
        let _ = bin.keep();
    }
    log::info!("{} removed from {}", app.id, suite.display());
    Ok(format!("{} was removed", app.name))
}

/// The one thing in `staging` must be `<id>/`, a real folder with the program, a marker naming
/// the app and a `fortibyte-app.json` with the app's id, name, the offered version and the
/// program's size; nothing in it may be a link.
fn check_unpacked(app: &CraftApp, key: &str, offered: &version::Version, staging: &Path) -> Result<(), String> {
    let top: Vec<_> = std::fs::read_dir(staging).map_err(|e| e.to_string())?.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
    let [only] = top.as_slice() else { return Err(format!("{} entries at the top", top.len())) };
    if only.file_name() != app.id {
        return Err("the top folder isn't the app's".into());
    }
    let dir = only.path();
    no_links(&dir, 0)?;
    if !is_app_folder(app, &dir) {
        return Err("no folder with the app's marker".into());
    }
    let exe = std::fs::symlink_metadata(dir.join(exe_name(app, key))).map_err(|_| "no program")?;
    if !exe.is_file() {
        return Err("the program isn't a file".into());
    }
    let info = app_info(app, &dir).ok_or("no fortibyte-app.json for this app")?;
    if version::parse(&info.versione).is_none_or(|v| version::compare(&v, offered) != std::cmp::Ordering::Equal) {
        return Err(format!("version {} instead of {offered}", info.versione));
    }
    if info.dimensione_exe.is_some_and(|size| size != exe.len()) {
        return Err("the program's size isn't the one in fortibyte-app.json".into());
    }
    Ok(())
}

pub(crate) fn no_links(dir: &Path, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("folders nested too deep".into());
    }
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if is_link(&meta) {
            return Err(format!("{} is a link", entry.path().display()));
        }
        if meta.is_dir() {
            no_links(&entry.path(), depth + 1)?;
        } else if !meta.is_file() {
            return Err(format!("{} isn't a file", entry.path().display()));
        }
    }
    Ok(())
}

/// Unpacks the archive for the catalog key `key` into `into`, where every entry must fit `layout`.
pub(crate) fn extract(key: &str, file: &Path, into: &Path, layout: &Layout<'_>) -> Result<(), ArchiveError> {
    if key == "linux-x64" {
        #[cfg(any(unix, test))]
        return untar(file, into, layout);
        #[cfg(not(any(unix, test)))]
        return Err(ArchiveError::Unreadable(".tar.gz archives aren't read on this system".into()));
    }
    #[cfg(any(windows, target_os = "macos"))]
    return unzip(file, into, layout);
    #[cfg(not(any(windows, target_os = "macos")))]
    Err(ArchiveError::Unreadable(".zip archives aren't read on this system".into()))
}

/// The relative path of an entry, checked: only plain names, the first being one of `layout`'s. A
/// file must be inside one of its folders, or be one of its files. `seen` catches the same path twice (case aside, as Windows
/// and macOS compare names).
fn entry_path(path: &Path, layout: &Layout<'_>, is_dir: bool, seen: &mut std::collections::BTreeSet<String>) -> Result<PathBuf, ArchiveError> {
    let (mut parts, mut top) = (0, "");
    for (i, component) in path.components().enumerate() {
        let Component::Normal(name) = component else { return Err(ArchiveError::Unsafe) };
        let name = name.to_str().ok_or(ArchiveError::Unsafe)?;
        if name.contains(['\\', ':']) || name.chars().any(char::is_control) {
            return Err(ArchiveError::Unsafe);
        }
        if i == 0 {
            top = name;
        }
        parts += 1;
    }
    let fits = if layout.folders.contains(&top) { is_dir || parts > 1 } else { !is_dir && parts == 1 && layout.files.contains(&top) };
    if !fits {
        return Err(ArchiveError::Outside);
    }
    let key = path.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase();
    // A folder may be listed more than once; a file only once, and never under a folder's name.
    let clash = if is_dir {
        seen.insert(format!("d:{key}"));
        seen.contains(&format!("f:{key}"))
    } else {
        !seen.insert(format!("f:{key}")) || seen.contains(&format!("d:{key}"))
    };
    if clash {
        return Err(ArchiveError::Unsafe);
    }
    Ok(path.to_path_buf())
}

/// Writes one file of an archive: exactly `size` bytes, into a file that didn't exist.
fn write_entry(reader: &mut dyn std::io::Read, target: &Path, size: u64, executable: bool) -> Result<(), ArchiveError> {
    use std::io::Read;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    }
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)
        .map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { ArchiveError::Unsafe } else { ArchiveError::Unreadable(e.to_string()) })?;
    let copied = std::io::copy(&mut reader.take(size.saturating_add(1)), &mut output).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    if copied != size {
        return Err(ArchiveError::Unreadable("an entry has an unexpected size".into()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if executable { 0o755 } else { 0o644 };
        std::fs::set_permissions(target, std::fs::Permissions::from_mode(mode)).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

#[cfg(any(windows, target_os = "macos"))]
fn unzip(file: &Path, into: &Path, layout: &Layout<'_>) -> Result<(), ArchiveError> {
    let file = std::fs::File::open(file).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    if archive.len() > MAX_ENTRIES {
        return Err(ArchiveError::TooBig);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
        // As the portable installer: a name that doesn't decode, or holds `\` or `:`, is unsafe; so
        // is an absolute one or one going up a folder, whatever the reader makes of it.
        if entry.name().map_or(true, |name| name.contains(['\\', ':']) || name.starts_with('/') || name.split('/').any(|part| part == "..")) {
            return Err(ArchiveError::Unsafe);
        }
        let mode = entry.unix_mode().unwrap_or(0) & 0o170000;
        let is_dir = entry.is_dir();
        // A link, or anything but a file or a folder.
        if mode == 0o120000 || (mode != 0 && mode != 0o100000 && mode != 0o040000) || (mode == 0o040000 && !is_dir) {
            return Err(ArchiveError::Unsafe);
        }
        let relative = entry.enclosed_name().ok_or(ArchiveError::Unsafe)?;
        let relative = entry_path(&relative, layout, is_dir, &mut seen)?;
        let target = into.join(&relative);
        if is_dir {
            std::fs::create_dir_all(&target).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
            continue;
        }
        total = total.checked_add(entry.size()).filter(|t| *t <= MAX_UNPACKED).ok_or(ArchiveError::TooBig)?;
        let executable = entry.unix_mode().is_some_and(|m| m & 0o111 != 0);
        let size = entry.size();
        write_entry(&mut entry, &target, size, executable)?;
    }
    Ok(())
}

#[cfg(any(unix, test))]
fn untar(file: &Path, into: &Path, layout: &Layout<'_>) -> Result<(), ArchiveError> {
    let gz = std::fs::File::open(file).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(gz));
    let mut seen = std::collections::BTreeSet::new();
    let (mut count, mut total) = (0usize, 0u64);
    for entry in archive.entries().map_err(|e| ArchiveError::Unreadable(e.to_string()))? {
        let mut entry = entry.map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
        count += 1;
        if count > MAX_ENTRIES {
            return Err(ArchiveError::TooBig);
        }
        let kind = entry.header().entry_type();
        // A pax global header only carries metadata.
        if kind == tar::EntryType::XGlobalHeader {
            continue;
        }
        let is_dir = kind.is_dir();
        // Links (symbolic or hard), devices and the like are never unpacked.
        if !is_dir && !kind.is_file() {
            return Err(ArchiveError::Unsafe);
        }
        let path = entry.path().map_err(|_| ArchiveError::Unsafe)?.into_owned();
        let relative = entry_path(&path, layout, is_dir, &mut seen)?;
        let target = into.join(&relative);
        if is_dir {
            std::fs::create_dir_all(&target).map_err(|e| ArchiveError::Unreadable(e.to_string()))?;
            continue;
        }
        let size = entry.size();
        total = total.checked_add(size).filter(|t| *t <= MAX_UNPACKED).ok_or(ArchiveError::TooBig)?;
        let executable = entry.header().mode().is_ok_and(|m| m & 0o111 != 0);
        write_entry(&mut entry, &target, size, executable)?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use artcraft_launcher_core::{Arch, InstallSource, Os};
    use std::collections::HashMap;
    use std::io::{Read, Write};

    const WINDOWS: Platform = Platform { os: Os::Windows, arch: Arch::X64 };
    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };

    fn slidebyte() -> &'static CraftApp {
        CraftApp::by_id("deckcraft").unwrap()
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::Digest;
        crate::http::hex(&sha2::Sha256::digest(bytes))
    }

    /// The files of an app folder at `version`: program, marker, version file, a licence.
    fn app_files(app: &CraftApp, key: &str, version: &str) -> Vec<(String, Vec<u8>, bool)> {
        let exe = format!("program of {} {version}", app.name).into_bytes();
        let info = format!(
            r#"{{"id": "{}", "nome": "{}", "versione": "{version}", "data_compilazione": "2026-12-05T13:14:52Z", "dimensione_exe": {}}}"#,
            app.id,
            app.name,
            exe.len()
        );
        vec![
            (format!("{}/{}", app.id, exe_name(app, key)), exe, true),
            (format!("{}/.fortibyte-app", app.id), app.name.as_bytes().to_vec(), false),
            (format!("{}/fortibyte-app.json", app.id), info.into_bytes(), false),
            (format!("{}/LICENSE-MIT", app.id), b"MIT".to_vec(), false),
        ]
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn zip_of(files: &[(String, Vec<u8>, bool)]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes, exec) in files {
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored)
                .unix_permissions(if *exec { 0o755 } else { 0o644 });
            out.start_file(name.as_str(), options).unwrap();
            out.write_all(bytes).unwrap();
        }
        out.finish().unwrap().into_inner()
    }

    fn tar_gz_of(files: &[(String, Vec<u8>, bool)], link: Option<(&str, &str)>) -> Vec<u8> {
        let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        let mut builder = tar::Builder::new(gz);
        for (name, bytes, exec) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(if *exec { 0o755 } else { 0o644 });
            header.set_entry_type(tar::EntryType::Regular);
            header.set_cksum();
            builder.append_data(&mut header, name, bytes.as_slice()).unwrap();
        }
        if let Some((name, to)) = link {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            builder.append_link(&mut header, name, to).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    /// The archive for the system the tests run on (a zip on Windows and macOS, a tarball on Linux).
    fn archive_here(files: &[(String, Vec<u8>, bool)]) -> Vec<u8> {
        #[cfg(any(windows, target_os = "macos"))]
        return zip_of(files);
        #[cfg(not(any(windows, target_os = "macos")))]
        tar_gz_of(files, None)
    }

    fn here() -> Platform {
        if cfg!(windows) {
            WINDOWS
        } else if cfg!(target_os = "macos") {
            Platform { os: Os::MacOs, arch: Arch::Arm64 }
        } else {
            LINUX
        }
    }

    /// A tiny HTTP server on 127.0.0.1 that answers GET with the files it was given.
    struct Server {
        base: String,
        files: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        hits: Arc<Mutex<Vec<String>>>,
        /// Every connection accepted, counted before anything is read from it.
        connections: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl Server {
        fn start() -> Self {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
            let files: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::default();
            let hits: Arc<Mutex<Vec<String>>> = Arc::default();
            let connections: Arc<std::sync::atomic::AtomicUsize> = Arc::default();
            let (served, seen, accepted) = (files.clone(), hits.clone(), connections.clone());
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    accepted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let Ok(mut stream) = stream else { continue };
                    let mut request = Vec::new();
                    let mut buf = [0u8; 1024];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        match stream.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => request.extend_from_slice(&buf[..n]),
                        }
                    }
                    let text = String::from_utf8_lossy(&request);
                    let path = text.split_whitespace().nth(1).unwrap_or("/").to_string();
                    seen.lock().unwrap().push(path.clone());
                    let body = served.lock().unwrap().get(&path).cloned();
                    let reply = match body {
                        Some(body) => {
                            let mut reply = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
                            reply.extend_from_slice(&body);
                            reply
                        }
                        None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
                    };
                    let _ = stream.write_all(&reply);
                }
            });
            Self { base, files, hits, connections }
        }

        fn connections(&self) -> usize {
            self.connections.load(std::sync::atomic::Ordering::SeqCst)
        }

        fn put(&self, path: &str, body: Vec<u8>) -> String {
            self.files.lock().unwrap().insert(path.to_string(), body);
            format!("{}{path}", self.base)
        }
    }

    fn catalog_with(app: &CraftApp, version: &str, key: &str, url: &str, size: usize, sha256: &str) -> Vec<u8> {
        format!(
            r#"{{"schema": "fortibyte-catalog-1", "generated_at": "2026-12-06T18:00:00Z", "apps": [
                {{"id": "{}", "name": "{}", "version": "{version}", "archives": {{"{key}": {{"url": "{url}", "size": {size}, "sha256": "{sha256}"}}}}}}
            ]}}"#,
            app.id, app.name
        )
        .into_bytes()
    }

    /// A suite folder with only the launcher in it.
    fn suite() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(format!("fortibyte-studio{}", std::env::consts::EXE_SUFFIX)), b"launcher").unwrap();
        dir
    }

    fn release_from(catalog: &Catalog, app: &CraftApp, platform: Platform) -> Release {
        match (Answer::Catalog(Arc::new(catalog.clone()))).latest(app, Some(platform)) {
            LatestRelease::Found(release) => release,
            other => panic!("no release: {other:?}"),
        }
    }

    fn run_install(suite: &Path, downloads: &Path, release: &Release, running: bool) -> Result<String, String> {
        let http = Http::new().unwrap();
        let stop = crate::http::Stop::default();
        let job = Job { app: slidebyte(), release, platform: here(), suite, downloads, wait: None };
        install(
            &job,
            &|asset, dest| http.download(&asset.url, dest, asset.size, asset.sha256.as_deref().unwrap_or_default(), &stop, &mut |_| {}),
            &|_| running,
            &|_| {},
        )
    }

    fn dev_state(url: &str) -> State {
        State::fixed(Some(CatalogSource::from_setting(Some(url)).unwrap()), None)
    }

    #[test]
    fn the_catalog_is_read_from_a_loopback_server_and_at_most_every_six_hours() {
        let server = Server::start();
        let app = slidebyte();
        let key = fortibyte::platform_key(here()).unwrap();
        let ext = fortibyte::archive_extension(key).unwrap();
        let archive = server.put(&format!("/files/slidebyte-0.7.0-{key}{ext}"), b"x".to_vec());
        let url = server.put("/catalog.json", catalog_with(app, "0.7.0", key, &archive, 1, &sha(b"x")));
        let state = dev_state(&url);
        let Answer::Catalog(catalog) = state.answer(false, 1_000) else { panic!("no catalog") };
        assert_eq!(catalog.app("deckcraft").unwrap().version.to_string(), "0.7.0");
        let release = release_from(&catalog, app, here());
        assert_eq!(release.assets[0].url, archive);
        // Within six hours the saved answer is used; a forced check, or one six hours later, reads again.
        state.answer(false, 1_000 + CHECK_EVERY - 1);
        assert_eq!(server.hits.lock().unwrap().iter().filter(|p| *p == "/catalog.json").count(), 1);
        state.answer(true, 1_000 + 60);
        state.answer(false, 1_000 + 60 + CHECK_EVERY);
        assert_eq!(server.hits.lock().unwrap().iter().filter(|p| *p == "/catalog.json").count(), 3);
        // An app the catalog doesn't list has no release; one listed under another name is ignored.
        let other = CraftApp::by_id("pdfcraft").unwrap();
        assert_eq!(Answer::Catalog(catalog.clone()).latest(other, Some(here())), LatestRelease::None);
    }

    #[test]
    fn with_checks_off_nothing_is_read_and_the_apps_are_told() {
        let server = Server::start();
        let url = server.put("/catalog.json", b"{}".to_vec());
        let file = tempfile::tempdir().unwrap();
        let switch = file.path().join("Fortibyte").join("update-check.json");
        let state = State::fixed(Some(CatalogSource::from_setting(Some(&url)).unwrap()), Some(switch.clone()));
        assert!(state.set_off(true));
        assert_eq!(std::fs::read_to_string(&switch).unwrap(), "{\"enabled\": false}\n");
        assert!(matches!(state.answer(true, 10), Answer::Off));
        assert_eq!(Answer::Off.latest(slidebyte(), Some(here())), LatestRelease::Failed(fortibyte::CHECKS_OFF.into()));
        assert!(server.hits.lock().unwrap().is_empty(), "the network was used with checks off");
        assert!(state.set_off(false));
        assert_eq!(std::fs::read_to_string(&switch).unwrap(), "{\"enabled\": true}\n");
    }

    #[test]
    fn only_a_loopback_address_or_a_local_file_replaces_the_published_catalog() {
        assert_eq!(CatalogSource::from_setting(None), Ok(CatalogSource::Published));
        assert_eq!(CatalogSource::from_setting(Some("  ")), Ok(CatalogSource::Published));
        assert!(matches!(CatalogSource::from_setting(Some("http://127.0.0.1:8080/catalog.json")), Ok(CatalogSource::Loopback(_))));
        for refused in [
            "https://example.com/catalog.json",
            "http://localhost:8080/catalog.json",
            "http://127.0.0.1.example.com:80/x",
            "http://127.0.0.1:8080/../x",
            "http://127.0.0.1:8080/",
            "relative/catalog.json",
        ] {
            assert!(CatalogSource::from_setting(Some(refused)).is_err(), "{refused}");
        }
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("catalog.json");
        std::fs::write(&file, b"{}").unwrap();
        assert_eq!(CatalogSource::from_setting(file.to_str()), Ok(CatalogSource::File(file)));
    }

    #[test]
    fn a_suite_folder_is_the_launchers_or_the_one_holding_its_app_bundle() {
        assert_eq!(suite_dir_of(Path::new("/suite/fortibyte-studio")), Some(PathBuf::from("/suite")));
        assert_eq!(suite_dir_of(Path::new("/Users/a/Fortibyte Suite/Fortibyte Studio.app/Contents/MacOS/fortibyte-studio")), Some(PathBuf::from("/Users/a/Fortibyte Suite")));
        assert_eq!(suite_dir_of(Path::new("/x/Contents/MacOS/fortibyte-studio")), Some(PathBuf::from("/x/Contents/MacOS")));
    }

    #[test]
    fn install_then_update_then_uninstall_in_the_suite_folder() {
        let server = Server::start();
        let app = slidebyte();
        let platform = here();
        let key = fortibyte::platform_key(platform).unwrap();
        let ext = fortibyte::archive_extension(key).unwrap();
        let suite = suite();
        let downloads = tempfile::tempdir().unwrap();

        // Install 0.7.0.
        let first = archive_here(&app_files(app, key, "0.7.0"));
        let url = server.put(&format!("/d/slidebyte-0.7.0-{key}{ext}"), first.clone());
        let catalog = Catalog::parse(&catalog_with(app, "0.7.0", key, &url, first.len(), &sha(&first)), Downloads::Loopback).unwrap();
        let release = release_from(&catalog, app, platform);
        assert_eq!(run_install(suite.path(), downloads.path(), &release, false).unwrap(), "Slidebyte installed: 0.7.0");
        let dir = suite.path().join("deckcraft");
        assert_eq!(std::fs::read_to_string(dir.join(".fortibyte-app")).unwrap(), "Slidebyte");
        assert_eq!(installed_version(app, suite.path()).unwrap().to_string(), "0.7.0");
        assert!(dir.join(exe_name(app, key)).is_file());
        // Nothing else is left in the suite folder, and the download is gone.
        let mut names: Vec<_> = std::fs::read_dir(suite.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names, ["deckcraft".to_string(), format!("fortibyte-studio{}", std::env::consts::EXE_SUFFIX)]);
        assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);

        // Installable from here: the copy is in the suite folder and the catalog isn't older.
        let installed = Installed {
            version: version::parse("0.7.0"),
            source: InstallSource::Launcher,
            location: dir.join(exe_name(app, key)).display().to_string(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        assert!(installable_in(app, &release, &installed, platform, suite.path()));

        // Update to 0.7.1: the new folder replaces the old one.
        let second = archive_here(&app_files(app, key, "0.7.1"));
        let url = server.put(&format!("/d/slidebyte-0.7.1-{key}{ext}"), second.clone());
        let newer = Catalog::parse(&catalog_with(app, "0.7.1", key, &url, second.len(), &sha(&second)), Downloads::Loopback).unwrap();
        let newer = release_from(&newer, app, platform);
        assert_eq!(run_install(suite.path(), downloads.path(), &newer, false).unwrap(), "Slidebyte updated to 0.7.1");
        assert_eq!(installed_version(app, suite.path()).unwrap().to_string(), "0.7.1");
        assert_eq!(std::fs::read(dir.join(exe_name(app, key))).unwrap(), b"program of Slidebyte 0.7.1");
        assert_eq!(std::fs::read_dir(suite.path()).unwrap().count(), 2, "no staging or backup folder is left");

        // The older release is not installable any more, and an install of it is refused.
        assert!(!installable_in(app, &release, &installed, platform, suite.path()));
        let refused = run_install(suite.path(), downloads.path(), &release, false).unwrap_err();
        assert!(refused.contains("older than the installed 0.7.1"), "{refused}");
        assert_eq!(installed_version(app, suite.path()).unwrap().to_string(), "0.7.1");

        // A running app is neither updated nor removed.
        let running = run_install(suite.path(), downloads.path(), &newer, true).unwrap_err();
        assert!(running.contains("is running"), "{running}");
        assert!(uninstall(app, suite.path(), &|_| true).unwrap_err().contains("is running"));

        // Uninstall removes the folder, and only it.
        assert_eq!(uninstall(app, suite.path(), &|_| false).unwrap(), "Slidebyte was removed");
        assert!(!dir.exists());
        assert_eq!(std::fs::read_dir(suite.path()).unwrap().count(), 1);
        assert!(uninstall(app, suite.path(), &|_| false).unwrap_err().contains("nothing to remove"));
    }

    /// With a wait, an update of an open app is downloaded and goes on once the app is closed; the
    /// wait can be called off, and then nothing changes.
    #[test]
    fn an_update_waits_for_the_open_app_to_close() {
        use std::cell::{Cell, RefCell};
        let server = Server::start();
        let app = slidebyte();
        let platform = here();
        let key = fortibyte::platform_key(platform).unwrap();
        let ext = fortibyte::archive_extension(key).unwrap();
        let suite = suite();
        let downloads = tempfile::tempdir().unwrap();
        for (name, bytes, _) in app_files(app, key, "0.7.0") {
            let path = suite.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, bytes).unwrap();
        }
        let archive = archive_here(&app_files(app, key, "0.7.1"));
        let url = server.put(&format!("/d/slidebyte-0.7.1-{key}{ext}"), archive.clone());
        let catalog = Catalog::parse(&catalog_with(app, "0.7.1", key, &url, archive.len(), &sha(&archive)), Downloads::Loopback).unwrap();
        let release = release_from(&catalog, app, platform);
        let http = Http::new().unwrap();
        let stop = crate::http::Stop::default();
        let update = |open: &Cell<u32>, wait: &dyn Fn() -> Result<(), String>, phases: &RefCell<Vec<JobPhase>>| {
            let job = Job { app, release: &release, platform, suite: suite.path(), downloads: downloads.path(), wait: Some(wait) };
            install(
                &job,
                &|asset, dest| http.download(&asset.url, dest, asset.size, asset.sha256.as_deref().unwrap_or_default(), &stop, &mut |_| {}),
                &|_| open.get() > 0,
                &|phase| phases.borrow_mut().push(phase),
            )
        };
        let version = || installed_version(app, suite.path()).unwrap().to_string();
        // Called off: the app stays open and as it is.
        let (open, phases) = (Cell::new(1), RefCell::new(Vec::new()));
        let called_off = update(&open, &|| Err(CANCELLED.to_string()), &phases);
        assert_eq!(called_off, Err(INSTALL_CANCELLED.to_string()));
        assert_eq!(phases.borrow().iter().filter(|p| **p == JobPhase::AppOpen).count(), 1);
        assert!(!phases.borrow().contains(&JobPhase::Installing));
        assert_eq!(version(), "0.7.0");
        // Closed at the third look.
        let (open, phases) = (Cell::new(3), RefCell::new(Vec::new()));
        let closing = || {
            assert_eq!(version(), "0.7.0", "updated while open");
            open.set(open.get() - 1);
            Ok(())
        };
        assert_eq!(update(&open, &closing, &phases), Ok("Slidebyte updated to 0.7.1".to_string()));
        assert_eq!(open.get(), 0);
        assert_eq!(version(), "0.7.1");
        assert_eq!(phases.borrow().last(), Some(&JobPhase::Installing));
    }

    #[test]
    fn a_download_with_the_wrong_sha256_is_not_installed() {
        let server = Server::start();
        let app = slidebyte();
        let platform = here();
        let key = fortibyte::platform_key(platform).unwrap();
        let ext = fortibyte::archive_extension(key).unwrap();
        let suite = suite();
        let downloads = tempfile::tempdir().unwrap();
        let archive = archive_here(&app_files(app, key, "0.7.0"));
        let url = server.put(&format!("/d/slidebyte-0.7.0-{key}{ext}"), archive.clone());
        let wrong = sha(b"something else");
        let catalog = Catalog::parse(&catalog_with(app, "0.7.0", key, &url, archive.len(), &wrong), Downloads::Loopback).unwrap();
        let release = release_from(&catalog, app, platform);
        // The download itself checks the SHA-256 ...
        let error = run_install(suite.path(), downloads.path(), &release, false).unwrap_err();
        assert!(error.contains("checksum") || error.contains("SHA-256"), "{error}");
        // ... and so does the install, whatever the download step says.
        let job = Job { app, release: &release, platform, suite: suite.path(), downloads: downloads.path(), wait: None };
        let error = install(&job, &|_, dest| std::fs::write(dest, &archive).map_err(|e| e.to_string()), &|_| false, &|_| {}).unwrap_err();
        assert!(error.contains("doesn't match the size or SHA-256"), "{error}");
        assert!(!suite.path().join("deckcraft").exists());
        assert_eq!(std::fs::read_dir(suite.path()).unwrap().count(), 1);
    }

    /// Installs an archive with these files, served as-is with its true checksum.
    fn install_files(files: &[(String, Vec<u8>, bool)], version: &str) -> (tempfile::TempDir, Result<String, String>) {
        let app = slidebyte();
        let platform = here();
        let key = fortibyte::platform_key(platform).unwrap();
        let archive = archive_here(files);
        let suite = suite();
        let downloads = tempfile::tempdir().unwrap();
        let release = Release {
            version: version::parse(version),
            assets: vec![Asset {
                name: format!("slidebyte-{version}-{key}{}", fortibyte::archive_extension(key).unwrap()),
                size: archive.len() as u64,
                url: format!("http://127.0.0.1:9/slidebyte-{version}-{key}"),
                sha256: Some(sha(&archive)),
            }],
            ..Release::default()
        };
        let job = Job { app, release: &release, platform, suite: suite.path(), downloads: downloads.path(), wait: None };
        let result = install(&job, &|_, dest| std::fs::write(dest, &archive).map_err(|e| e.to_string()), &|_| false, &|_| {});
        (suite, result)
    }

    #[test]
    fn an_archive_with_files_outside_the_app_folder_is_refused() {
        let app = slidebyte();
        let key = fortibyte::platform_key(here()).unwrap();
        let mut files = app_files(app, key, "0.7.0");
        files.push(("pdfcraft/pdfcraft.exe".into(), b"another app".to_vec(), true));
        let (suite, result) = install_files(&files, "0.7.0");
        assert!(result.unwrap_err().contains("outside its deckcraft folder"));
        // Nothing of it reached the suite folder.
        assert_eq!(std::fs::read_dir(suite.path()).unwrap().count(), 1);
        let mut loose = app_files(app, key, "0.7.0");
        loose.push(("README.txt".into(), b"loose".to_vec(), false));
        assert!(install_files(&loose, "0.7.0").1.unwrap_err().contains("outside its deckcraft folder"));
    }

    #[test]
    fn an_archive_of_another_version_or_app_is_refused() {
        let app = slidebyte();
        let key = fortibyte::platform_key(here()).unwrap();
        // The catalog says 0.7.1, the archive holds 0.7.0.
        let (suite, result) = install_files(&app_files(app, key, "0.7.0"), "0.7.1");
        assert!(result.unwrap_err().contains("doesn't hold version 0.7.1"));
        assert_eq!(std::fs::read_dir(suite.path()).unwrap().count(), 1);
        // A marker with another name.
        let mut files = app_files(app, key, "0.7.0");
        files[1].1 = b"Pdfbyte".to_vec();
        assert!(install_files(&files, "0.7.0").1.unwrap_err().contains("doesn't hold version 0.7.0"));
        // No program.
        let files: Vec<_> = app_files(app, key, "0.7.0").into_iter().skip(1).collect();
        assert!(install_files(&files, "0.7.0").1.unwrap_err().contains("doesn't hold version 0.7.0"));
    }

    #[test]
    fn a_folder_without_the_apps_marker_is_neither_replaced_nor_removed() {
        let app = slidebyte();
        let suite = suite();
        let theirs = suite.path().join("deckcraft");
        std::fs::create_dir(&theirs).unwrap();
        std::fs::write(theirs.join("notes.txt"), b"the user's").unwrap();
        let error = uninstall(app, suite.path(), &|_| false).unwrap_err();
        assert!(error.contains("isn't a folder of Slidebyte"), "{error}");
        // A marker with another app's name doesn't count either.
        std::fs::write(theirs.join(".fortibyte-app"), b"Pdfbyte").unwrap();
        assert!(uninstall(app, suite.path(), &|_| false).is_err());
        assert!(theirs.join("notes.txt").is_file());
        // Nor is an install written over it.
        let key = fortibyte::platform_key(here()).unwrap();
        let archive = archive_here(&app_files(app, key, "0.7.0"));
        let release = Release {
            version: version::parse("0.7.0"),
            assets: vec![Asset {
                name: format!("slidebyte-0.7.0-{key}{}", fortibyte::archive_extension(key).unwrap()),
                size: archive.len() as u64,
                url: "http://127.0.0.1:9/x".into(),
                sha256: Some(sha(&archive)),
            }],
            ..Release::default()
        };
        let downloads = tempfile::tempdir().unwrap();
        let job = Job { app, release: &release, platform: here(), suite: suite.path(), downloads: downloads.path(), wait: None };
        let error = install(&job, &|_, dest| std::fs::write(dest, &archive).map_err(|e| e.to_string()), &|_| false, &|_| {}).unwrap_err();
        assert!(error.contains("wasn't installed by Fortibyte Studio"), "{error}");
        assert_eq!(std::fs::read(theirs.join("notes.txt")).unwrap(), b"the user's");
    }

    #[test]
    fn tarballs_refuse_links_unsafe_paths_and_files_outside_the_app_folder() {
        let app = slidebyte();
        let files = app_files(app, "linux-x64", "0.7.0");
        // Each archive is unpacked into its own folder, kept until the test ends.
        let dir = tempfile::tempdir().unwrap();
        let unpack = |name: &str, bytes: Vec<u8>| {
            let file = dir.path().join(format!("{name}.tar.gz"));
            std::fs::write(&file, bytes).unwrap();
            let into = dir.path().join(name);
            std::fs::create_dir(&into).unwrap();
            extract("linux-x64", &file, &into, &Layout { folders: &[app.id], files: &[] }).map(|()| into)
        };
        let into = unpack("good", tar_gz_of(&files, None)).unwrap();
        check_unpacked(app, "linux-x64", &version::parse("0.7.0").unwrap(), &into).unwrap();
        assert_eq!(unpack("link", tar_gz_of(&files, Some(("deckcraft/link", "/etc/passwd")))).unwrap_err(), ArchiveError::Unsafe);
        let mut outside = files.clone();
        outside.push(("other/file".into(), b"x".to_vec(), false));
        assert_eq!(unpack("outside", tar_gz_of(&outside, None)).unwrap_err(), ArchiveError::Outside);
        // tar::Builder refuses `..` itself: write the name into the header by hand.
        let mut escape = tar::Header::new_gnu();
        escape.as_gnu_mut().unwrap().name[..15].copy_from_slice(b"deckcraft/../x\0");
        escape.set_size(1);
        escape.set_mode(0o644);
        escape.set_entry_type(tar::EntryType::Regular);
        escape.set_cksum();
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        builder.append(&escape, &b"x"[..]).unwrap();
        assert_eq!(unpack("escape", builder.into_inner().unwrap().finish().unwrap()).unwrap_err(), ArchiveError::Unsafe);
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn zips_refuse_unsafe_paths_links_and_duplicates() {
        let app = slidebyte();
        let unpack = |bytes: Vec<u8>| {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("a.zip");
            std::fs::write(&file, bytes).unwrap();
            let into = dir.path().join("out");
            std::fs::create_dir(&into).unwrap();
            extract("windows-x64", &file, &into, &Layout { folders: &[app.id], files: &[] })
        };
        let file = |name: &str| vec![(name.to_string(), b"x".to_vec(), false)];
        assert_eq!(unpack(zip_of(&file("deckcraft/../escape.txt"))).unwrap_err(), ArchiveError::Unsafe);
        assert_eq!(unpack(zip_of(&file("/deckcraft/abs.txt"))).unwrap_err(), ArchiveError::Unsafe);
        assert_eq!(unpack(zip_of(&file("deckcraft\\back.txt"))).unwrap_err(), ArchiveError::Unsafe);
        assert_eq!(unpack(zip_of(&file("C:/deckcraft/x.txt"))).unwrap_err(), ArchiveError::Unsafe);
        assert_eq!(unpack(zip_of(&file("elsewhere.txt"))).unwrap_err(), ArchiveError::Outside);
        let mut twice = file("deckcraft/a.txt");
        twice.extend(file("deckcraft/A.TXT"));
        assert_eq!(unpack(zip_of(&twice)).unwrap_err(), ArchiveError::Unsafe);
        // A symbolic link stored the Unix way.
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        out.add_symlink("deckcraft/link", "/etc/passwd", zip::write::SimpleFileOptions::default()).unwrap();
        assert_eq!(unpack(out.finish().unwrap().into_inner()).unwrap_err(), ArchiveError::Unsafe);
    }

    #[test]
    fn the_update_check_file_says_whether_apps_may_look() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Fortibyte").join("update-check.json");
        write_update_check(&path, true).unwrap();
        let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(value, serde_json::json!({"enabled": true}));
        write_update_check(&path, false).unwrap();
        let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(value, serde_json::json!({"enabled": false}));
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "no temporary file is left");
    }

    const LAUNCHER_PAGE: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2027.01.01";

    /// A catalog whose `launcher` entry is at `version`, with `release_url`, and no apps.
    fn catalog_announcing_launcher(version: &str, release_url: &str) -> Vec<u8> {
        format!(
            r#"{{"schema": "fortibyte-catalog-1", "generated_at": "2026-12-06T18:00:00Z",
                "launcher": {{"id": "craft-launcher", "name": "Fortibyte Studio", "version": "{version}", "release_url": "{release_url}", "archives": {{}}}},
                "apps": []}}"#
        )
        .into_bytes()
    }

    #[test]
    fn a_newer_launcher_in_the_catalog_is_announced_with_its_release_page() {
        let this = env!("CARGO_PKG_VERSION");
        let server = Server::start();
        let url = server.put("/catalog.json", catalog_announcing_launcher("99.0.0", LAUNCHER_PAGE));
        let state = dev_state(&url);
        let offer = state.answer(false, 1_000).launcher_update(this).expect("Fortibyte Studio 99.0.0 isn't announced");
        assert_eq!((offer.version.to_string().as_str(), offer.release_url.as_str()), ("99.0.0", LAUNCHER_PAGE));
        assert_eq!(server.connections(), 1);
        // This launcher's own version, an older one, a version that isn't SemVer, a page outside
        // the public repository's releases: nothing to announce.
        for (version, page) in [
            (this, LAUNCHER_PAGE),
            ("0.20.4", LAUNCHER_PAGE),
            ("99", LAUNCHER_PAGE),
            ("99.0.0", "https://github.com/HariSeldon343/fortibyte-suite/issues/1"),
            ("99.0.0", "https://example.com/fortibyte-studio-99.0.0.zip"),
        ] {
            server.put("/catalog.json", catalog_announcing_launcher(version, page));
            assert_eq!(state.answer(true, 2_000).launcher_update(this), None, "{version} {page}");
        }
        assert_eq!(server.connections(), 6);
    }

    #[test]
    fn with_checks_off_the_launcher_is_not_announced_and_nothing_is_asked() {
        let this = env!("CARGO_PKG_VERSION");
        let server = Server::start();
        let url = server.put("/catalog.json", catalog_announcing_launcher("99.0.0", LAUNCHER_PAGE));
        let state = dev_state(&url);
        assert!(state.set_off(true));
        for (force, now) in [(false, 10), (true, 20), (false, 20 + CHECK_EVERY)] {
            let answer = state.answer(force, now);
            assert!(matches!(answer, Answer::Off));
            assert_eq!(answer.launcher_update(this), None);
        }
        assert_eq!(server.connections(), 0, "the network was used with checks off");
        // Turned on again, the catalog is read and the launcher announced.
        assert!(state.set_off(false));
        assert!(state.answer(false, 30).launcher_update(this).is_some());
        assert_eq!(server.connections(), 1);
    }

    /// An app the suite lists but hasn't published yet ("Coming soon") is offered as soon as the
    /// catalog has a release of it, with no new launcher.
    #[test]
    fn an_app_coming_soon_gets_a_release_once_the_catalog_lists_it() {
        let server = Server::start();
        let app = CraftApp::by_id("anicraft").unwrap();
        assert_eq!(app.name, "Animabyte");
        let key = fortibyte::platform_key(here()).unwrap();
        let ext = fortibyte::archive_extension(key).unwrap();
        let archive = server.put(&format!("/files/animabyte-0.3.0-{key}{ext}"), b"x".to_vec());
        // Not in the catalog: no release.
        let url = server.put("/catalog.json", catalog_with(slidebyte(), "0.7.0", key, &archive.replace("animabyte-0.3.0", "slidebyte-0.7.0"), 1, &sha(b"x")));
        let state = dev_state(&url);
        let Answer::Catalog(catalog) = state.answer(false, 1_000) else { panic!("no catalog") };
        assert_eq!(Answer::Catalog(catalog).latest(app, Some(here())), LatestRelease::None);
        // Listed with an archive for this system: its release, with that archive.
        server.put("/catalog.json", catalog_with(app, "0.3.0", key, &archive, 1, &sha(b"x")));
        let Answer::Catalog(catalog) = state.answer(true, 1_060) else { panic!("no catalog") };
        let release = release_from(&catalog, app, here());
        assert_eq!(release.version.as_ref().map(ToString::to_string).as_deref(), Some("0.3.0"));
        assert_eq!(fortibyte::platform_asset(&release, here()).map(|a| a.url.as_str()), Some(archive.as_str()));
        assert!(fortibyte::is_catalog_release(&release));
    }
}
