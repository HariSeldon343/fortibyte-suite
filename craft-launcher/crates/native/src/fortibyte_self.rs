//! Fortibyte: Fortibyte Studio replacing itself with the newer version the catalog announces, and
//! the updates the suite's apps ask it for.
//!
//! A copy that can be replaced is the one of the released archives: the program (on macOS
//! `Fortibyte Studio.app`) under its own name in a suite folder this account can write. Its
//! archive is downloaded and checked like an app's, size and SHA-256 against the catalog, and
//! unpacked inside the suite folder. Then the program in use is renamed aside, the new one takes
//! its name, and it must start and say it is the announced version; otherwise the old one gets its
//! name back. Only then is it started for good: it asks this launcher for its place
//! (`single_instance`) as this one quits, and deletes the old copy ([`tidy`]).
//!
//! An app that was told of its own update starts Fortibyte Studio with [`UPDATE_FLAG`] and its id.
//! Whichever copy then runs finds the id in a file of the launcher's own data folder.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use artcraft_launcher_core::fortibyte::Archive;
use artcraft_launcher_core::protocol::JobPhase;
use artcraft_launcher_core::release::Asset;
use artcraft_launcher_core::version::{self, Version};
use artcraft_launcher_core::{CraftApp, Platform};

use crate::fortibyte_suite::{Layout, download, extract, is_link, no_links, read_small, same_file, writable};
use crate::paths::Paths;

/// `fortibyte-studio --update <id>`: update that app of the suite folder.
pub const UPDATE_FLAG: &str = "--update";
/// The name of the launcher in messages.
const NAME: &str = "Fortibyte Studio";
const LICENSES: &str = "fortibyte-studio-licenses";
/// The program replaced by an update, until the new one deletes it.
const OLD: &str = ".fortibyte-studio-old-";
/// How long the new program may take to say its version: an antivirus looks at it first.
const STARTS_WITHIN: Duration = Duration::from_secs(60);
/// An app's request older than this is forgotten.
const REQUEST_FRESH: Duration = Duration::from_secs(120);

/// The launcher's own entry in the suite folder for the catalog key `key`.
fn entry(key: &str) -> &'static str {
    match key {
        "windows-x64" => "fortibyte-studio.exe",
        "macos-arm64" => "Fortibyte Studio.app",
        _ => "fortibyte-studio",
    }
}

/// The program of the launcher at `<suite>/<entry>`.
fn program(key: &str, entry: &Path) -> PathBuf {
    if key == "macos-arm64" { entry.join("Contents").join("MacOS").join("Fortibyte Studio") } else { entry.to_path_buf() }
}

/// The catalog key of the archive this copy can be replaced with, if it can be.
pub fn replaceable(platform: Option<Platform>) -> Option<&'static str> {
    if crate::process::in_sandbox() {
        return None;
    }
    let key = artcraft_launcher_core::fortibyte::platform_key(platform?)?;
    let exe = std::env::current_exe().ok()?;
    let suite = crate::fortibyte_suite::suite_dir_of(&exe)?;
    replaceable_in(key, &exe, &suite).then_some(key)
}

fn replaceable_in(key: &str, exe: &Path, suite: &Path) -> bool {
    let entry = suite.join(entry(key));
    same_file(exe, &program(key, &entry)) && std::fs::symlink_metadata(&entry).is_ok_and(|meta| !is_link(&meta)) && writable(suite)
}

/// The newer Fortibyte Studio to put in place of the one in `suite`.
pub struct Update<'a> {
    pub version: &'a Version,
    pub archive: &'a Archive,
    /// The catalog key of `archive`.
    pub key: &'a str,
    pub suite: &'a Path,
    /// Where the download is kept until it is installed.
    pub downloads: &'a Path,
}

/// Downloads `update` with `fetch` and puts it in place. `last` is called when everything is
/// ready, and returns once the launcher may be replaced and restart. `says` runs the new program
/// and returns the version it says it is; `start` starts it for good. On success the caller quits.
pub fn replace(
    update: &Update<'_>,
    fetch: &dyn Fn(&Asset, &Path) -> Result<(), String>,
    phase: &dyn Fn(JobPhase),
    last: &dyn Fn() -> Result<(), String>,
    says: &dyn Fn(&Path) -> Result<String, String>,
    start: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let Update { version, archive, key, suite, downloads } = *update;
    let asset = Asset { name: archive.name.clone(), size: archive.size, url: archive.url.clone(), sha256: Some(archive.sha256.clone()) };
    let file = download(NAME, &asset, &archive.sha256, downloads, fetch, phase)?;

    phase(JobPhase::Installing);
    let staging = tempfile::Builder::new()
        .prefix(".fortibyte-install-")
        .tempdir_in(suite)
        .map_err(|e| format!("Couldn't prepare the installation of {NAME}: {e}"))?;
    let own = entry(key);
    let layout = if key == "macos-arm64" { Layout { folders: &[own, LICENSES], files: &[] } } else { Layout { folders: &[LICENSES], files: &[own] } };
    extract(key, &file, staging.path(), &layout).map_err(|e| e.message(NAME, own))?;
    let staged = staging.path().join(own);
    let not_it = |why: String| {
        log::warn!("the archive of {NAME} doesn't hold it: {why}");
        format!("The archive of {NAME} doesn't hold version {version} of the app, so it wasn't installed.")
    };
    no_links(staging.path(), 0).map_err(not_it)?;
    if !std::fs::symlink_metadata(program(key, &staged)).is_ok_and(|meta| meta.is_file()) {
        return Err(not_it("no program".into()));
    }

    last()?;
    phase(JobPhase::Installing);
    let place = suite.join(own);
    let aside = aside(suite, key);
    let refused = staging.path().join("refused");
    let in_place = |e: std::io::Error| format!("Couldn't put the new {NAME} in place: {e}");
    std::fs::rename(&place, &aside).map_err(in_place)?;
    if let Err(e) = std::fs::rename(&staged, &place) {
        return Err(put_back(&place, &aside, &refused, in_place(e)));
    }
    let started = says(&program(key, &place))
        .and_then(|said| {
            let said = said.trim();
            let it = said.rsplit(' ').next().and_then(version::parse).is_some_and(|v| version::compare(&v, version).is_eq());
            if it { Ok(()) } else { Err(format!("it says it is {:?}", said.chars().take(80).collect::<String>())) }
        })
        .and_then(|()| start(&place));
    if let Err(why) = started {
        log::warn!("the new {NAME} doesn't start: {why}");
        let message = format!("The new {NAME} doesn't start here ({why}), so this one stays.");
        return Err(put_back(&place, &aside, &refused, message));
    }
    // The licences of the new version; the program counts more.
    let licenses = suite.join(LICENSES);
    let new = staging.path().join(LICENSES);
    if new.is_dir()
        && std::fs::symlink_metadata(&licenses).map_or(true, |meta| meta.is_dir() && !is_link(&meta))
        && let Err(e) = crate::install::swap_into_place(&new, &licenses)
    {
        log::warn!("couldn't replace {}: {e}", licenses.display());
    }
    let _ = std::fs::remove_file(&file);
    log::info!("{NAME} {version} is in {}", place.display());
    Ok(())
}

/// After a failure: the new program, if it got there, moves to `refused` and the old one gets its
/// name back. Returns what to tell the person.
fn put_back(place: &Path, aside: &Path, refused: &Path, message: String) -> String {
    let moved = if std::fs::symlink_metadata(place).is_ok() { std::fs::rename(place, refused) } else { Ok(()) };
    match moved.and_then(|()| std::fs::rename(aside, place)) {
        Ok(()) => message,
        Err(e) => format!("{message} Couldn't restore the old copy ({e}): it was kept at {}", aside.display()),
    }
}

/// A name in `suite` for the program being replaced.
fn aside(suite: &Path, key: &str) -> PathBuf {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let extension = Path::new(entry(key)).extension().and_then(|e| e.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    suite.join(format!("{OLD}{stamp}{extension}"))
}

/// Whether `name` is one [`aside`] makes.
fn is_aside(name: &str) -> bool {
    name.strip_prefix(OLD).is_some_and(|rest| {
        let stamp = rest.split('.').next().unwrap_or_default();
        !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit()) && matches!(&rest[stamp.len()..], "" | ".exe" | ".app")
    })
}

/// Deletes the copies earlier updates replaced, in `suite`. Returns whether none is left.
fn tidy_in(suite: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(suite) else { return true };
    let mut clean = true;
    for found in entries.flatten().filter(|found| found.file_name().to_str().is_some_and(is_aside)) {
        let path = found.path();
        let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
        let removed = if meta.is_dir() && !is_link(&meta) { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        if let Err(e) = removed {
            log::debug!("couldn't delete {} yet: {e}", path.display());
            clean = false;
        }
    }
    clean
}

/// As the launcher starts: on its own thread, deletes the copy an update replaced, which may still
/// be quitting, and on Windows tells the list of installed apps this version.
pub fn tidy() {
    let Some(suite) = std::env::current_exe().ok().and_then(|exe| crate::fortibyte_suite::suite_dir_of(&exe)) else { return };
    std::thread::spawn(move || {
        #[cfg(windows)]
        if let Err(e) = windows::tell_installed_apps(&suite) {
            log::debug!("the list of installed apps keeps its version: {e}");
        }
        for _ in 0..40 {
            if tidy_in(&suite) {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

/// Runs the launcher's program at `path` with `--version` and returns what it prints.
pub fn says(path: &Path) -> Result<String, String> {
    let mut cmd = crate::process::command(path);
    cmd.arg("--version");
    crate::process::run_command(cmd, NAME, STARTS_WITHIN)
}

/// Starts the launcher at `<suite>/<entry>`.
pub fn start(entry: &Path) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        // `-n`: a new one, although this one is still running.
        let mut cmd = crate::process::command("/usr/bin/open");
        cmd.arg("-n").arg(entry);
        crate::process::run_command(cmd, "open", STARTS_WITHIN).map(drop)
    } else {
        crate::process::launch_binary(entry, &[])
    }
}

/// The app whose id follows [`UPDATE_FLAG`] in `args`, when it is one of the suite.
pub fn update_asked(args: &[String]) -> Option<&'static CraftApp> {
    let at = args.iter().position(|arg| arg == UPDATE_FLAG)?;
    CraftApp::by_id(args.get(at + 1)?)
}

fn request_file(paths: &Paths) -> PathBuf {
    paths.data.join("update-request")
}

/// Leaves `app`'s request for the launcher that runs, this one or the one already open.
pub fn leave_request(paths: &Paths, app: &CraftApp) -> std::io::Result<()> {
    std::fs::create_dir_all(&paths.data)?;
    std::fs::write(request_file(paths), app.id)
}

/// Takes the request an app left, if it left one just now.
pub fn take_request(paths: &Paths) -> Option<&'static CraftApp> {
    let file = request_file(paths);
    let left = std::fs::symlink_metadata(&file).ok()?.modified().ok();
    let id = read_small(&file, 64);
    let _ = std::fs::remove_file(&file);
    let fresh = left.and_then(|left| SystemTime::now().duration_since(left).ok()).is_none_or(|age| age <= REQUEST_FRESH);
    id.filter(|_| fresh).and_then(|id| CraftApp::by_id(id.trim()))
}

#[cfg(windows)]
mod windows {
    use std::path::Path;

    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};

    /// The installer's entry (`AppId` in packaging/windows/fortibyte-studio.iss).
    const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7B0C5E0B-6C1D-4C8E-9F57-1E6B3A2C9D41}_is1";

    /// When the installer put this copy in `suite`, its entry in Settings › Apps says this version.
    pub fn tell_installed_apps(suite: &Path) -> std::io::Result<()> {
        let key = match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(ENTRY, KEY_READ | KEY_WRITE) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            key => key?,
        };
        let location: String = key.get_value("InstallLocation")?;
        let said: String = key.get_value("DisplayVersion")?;
        if said != env!("CARGO_PKG_VERSION") && crate::fortibyte_suite::same_file(Path::new(&location), suite) {
            key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::io::Write;

    const KEY: &str = if cfg!(windows) {
        "windows-x64"
    } else if cfg!(target_os = "macos") {
        "macos-arm64"
    } else {
        "linux-x64"
    };

    fn sha(bytes: &[u8]) -> String {
        use sha2::Digest;
        crate::http::hex(&sha2::Sha256::digest(bytes))
    }

    /// The path of the program inside the archive for this system.
    fn program_name() -> String {
        program(KEY, Path::new(entry(KEY))).to_string_lossy().replace('\\', "/")
    }

    /// An archive for this system.
    fn archive_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        #[cfg(any(windows, target_os = "macos"))]
        {
            let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            for (name, bytes) in files {
                let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).unix_permissions(0o755);
                out.start_file(*name, options).unwrap();
                out.write_all(bytes).unwrap();
            }
            out.finish().unwrap().into_inner()
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
            let mut builder = tar::Builder::new(gz);
            for (name, bytes) in files {
                let mut header = tar::Header::new_gnu();
                header.set_size(bytes.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                builder.append_data(&mut header, name, *bytes).unwrap();
            }
            let mut gz = builder.into_inner().unwrap();
            gz.flush().unwrap();
            gz.finish().unwrap()
        }
    }

    /// A suite folder with an old launcher and an app.
    fn suite() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join(program_name());
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::write(program, b"old launcher").unwrap();
        std::fs::create_dir_all(dir.path().join(LICENSES)).unwrap();
        std::fs::write(dir.path().join(LICENSES).join("NOTICE"), b"old notice").unwrap();
        std::fs::create_dir_all(dir.path().join("pdfcraft")).unwrap();
        dir
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    /// The names in a suite folder with nothing left over.
    fn clean() -> Vec<String> {
        let mut names = vec![entry(KEY).to_string(), LICENSES.to_string(), "pdfcraft".to_string()];
        names.sort();
        names
    }

    fn launcher(suite: &Path) -> String {
        std::fs::read_to_string(suite.join(program_name())).unwrap()
    }

    struct Run {
        result: Result<(), String>,
        started: Vec<PathBuf>,
        phases: Vec<JobPhase>,
    }

    /// An update of the launcher in `suite` to 1.1.0 from `bytes`, whose program says `said`.
    fn run(suite: &Path, bytes: &[u8], sha256: &str, said: Result<&str, &str>, last: Result<(), String>, starts: Result<(), String>) -> Run {
        let downloads = tempfile::tempdir().unwrap();
        let version = Version::parse("1.1.0").unwrap();
        let archive = Archive { url: "https://example.invalid/x".into(), name: "fortibyte-studio.archive".into(), size: bytes.len() as u64, sha256: sha256.into() };
        let update = Update { version: &version, archive: &archive, key: KEY, suite, downloads: downloads.path() };
        let (started, phases) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let asked = Cell::new(false);
        let result = replace(
            &update,
            &|_, to| std::fs::write(to, bytes).map_err(|e| e.to_string()),
            &|phase| phases.borrow_mut().push(phase),
            &|| {
                asked.set(true);
                // Nothing has moved yet: the launcher can still be told not to restart.
                assert_eq!(launcher(suite), "old launcher");
                last.clone()
            },
            &|path| {
                assert!(asked.get(), "replaced before it could");
                assert_eq!(path, suite.join(program_name()), "the new program is checked where it stays");
                assert_eq!(launcher(suite), "new launcher");
                said.map(str::to_string).map_err(str::to_string)
            },
            &|entry| {
                started.borrow_mut().push(entry.to_path_buf());
                starts.clone()
            },
        );
        Run { result, started: started.into_inner(), phases: phases.into_inner() }
    }

    fn new_archive() -> Vec<u8> {
        let notice = format!("{LICENSES}/NOTICE");
        archive_of(&[(program_name().as_str(), b"new launcher"), (notice.as_str(), b"new notice")])
    }

    #[test]
    fn the_launcher_is_replaced_started_and_its_old_copy_deleted() {
        let suite = suite();
        let bytes = new_archive();
        let done = run(suite.path(), &bytes, &sha(&bytes), Ok("artcraft-launcher 1.1.0\n"), Ok(()), Ok(()));
        assert_eq!(done.result, Ok(()));
        assert_eq!(done.started, [suite.path().join(entry(KEY))]);
        assert!(done.phases.contains(&JobPhase::Verifying) && done.phases.contains(&JobPhase::Installing));
        assert_eq!(launcher(suite.path()), "new launcher");
        assert_eq!(std::fs::read(suite.path().join(LICENSES).join("NOTICE")).unwrap(), b"new notice");
        // The old program waits for the new one to delete it, and nothing else is left.
        let left: Vec<_> = names(suite.path()).into_iter().filter(|name| !clean().contains(name)).collect();
        assert!(left.len() == 1 && is_aside(&left[0]), "{left:?}");
        assert!(tidy_in(suite.path()));
        assert_eq!(names(suite.path()), clean());
    }

    #[test]
    fn a_launcher_that_doesnt_start_or_is_another_version_leaves_the_old_one_in_place() {
        let bytes = new_archive();
        for (said, starts) in [
            (Err("blocked"), Ok(())),
            (Ok("artcraft-launcher 1.0.9"), Ok(())),
            (Ok(""), Ok(())),
            (Ok("artcraft-launcher 1.1.0"), Err("couldn't start it".to_string())),
        ] {
            let suite = suite();
            let done = run(suite.path(), &bytes, &sha(&bytes), said, Ok(()), starts);
            assert!(done.result.unwrap_err().contains("so this one stays"), "{said:?}");
            assert_eq!(launcher(suite.path()), "old launcher", "{said:?}");
            assert_eq!(names(suite.path()), clean(), "{said:?}");
            assert_eq!(std::fs::read(suite.path().join(LICENSES).join("NOTICE")).unwrap(), b"old notice");
        }
    }

    #[test]
    fn nothing_moves_with_a_wrong_download_a_wrong_archive_or_the_wait_called_off() {
        let good = new_archive();
        let other = archive_of(&[(program_name().as_str(), b"new launcher"), ("pdfcraft/pdfcraft", b"x")]);
        let empty = archive_of(&[(format!("{LICENSES}/NOTICE").as_str(), b"new notice")]);
        for (bytes, sha256, last, message) in [
            (&good, sha(b"something else"), Ok(()), "doesn't match"),
            (&other, sha(&other), Ok(()), "outside"),
            (&empty, sha(&empty), Ok(()), "doesn't hold version 1.1.0"),
            (&good, sha(&good), Err("cancelled".to_string()), "cancelled"),
        ] {
            let suite = suite();
            let done = run(suite.path(), bytes, &sha256, Ok("artcraft-launcher 1.1.0"), last, Ok(()));
            let error = done.result.unwrap_err();
            assert!(error.contains(message), "{error}");
            assert!(done.started.is_empty());
            assert_eq!(launcher(suite.path()), "old launcher");
            assert_eq!(names(suite.path()), clean(), "{message}");
        }
    }

    #[test]
    fn only_the_released_program_in_its_suite_folder_is_replaceable() {
        let suite = suite();
        let exe = suite.path().join(program_name());
        assert!(replaceable_in(KEY, &exe, suite.path()));
        let built = suite.path().join(format!("artcraft-launcher{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&built, b"x").unwrap();
        assert!(!replaceable_in(KEY, &built, suite.path()));
        assert!(!replaceable_in(KEY, &exe, &suite.path().join("pdfcraft")));
        // The tests' own program is not a released one.
        assert_eq!(replaceable(Some(Platform { os: artcraft_launcher_core::Os::Windows, arch: artcraft_launcher_core::Arch::X64 })), None);
    }

    #[test]
    fn only_copies_set_aside_by_an_update_are_deleted() {
        for name in [".fortibyte-studio-old-17", ".fortibyte-studio-old-17.exe", ".fortibyte-studio-old-17.app"] {
            assert!(is_aside(name), "{name}");
        }
        for name in [".fortibyte-studio-old-", ".fortibyte-studio-old-x.exe", ".fortibyte-studio-old-17.txt", "fortibyte-studio.exe", "fortibyte-studio-old-17"] {
            assert!(!is_aside(name), "{name}");
        }
        assert!(is_aside(aside(Path::new("/s"), KEY).file_name().unwrap().to_str().unwrap()));
    }

    #[test]
    fn an_app_leaves_its_request_once() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let asked = |list: &[&str]| update_asked(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>()).map(|app| app.id);
        assert_eq!(asked(&["--update", "pdfcraft"]), Some("pdfcraft"));
        for wrong in [&["--update"][..], &["--update", "../pdfcraft"], &["--update", "nope"], &["pdfcraft"], &[]] {
            assert_eq!(asked(wrong), None, "{wrong:?}");
        }
        let taken = || take_request(&paths).map(|app| app.id);
        let leave = || leave_request(&paths, CraftApp::by_id("pdfcraft").unwrap()).unwrap();
        assert_eq!(taken(), None);
        leave();
        assert_eq!(taken(), Some("pdfcraft"));
        assert_eq!(taken(), None, "taken twice");
        // Something else in the file, or one left long ago.
        std::fs::write(request_file(&paths), "../../x").unwrap();
        assert_eq!(taken(), None);
        leave();
        let old = SystemTime::now() - REQUEST_FRESH - Duration::from_secs(60);
        std::fs::File::options().write(true).open(request_file(&paths)).unwrap().set_modified(old).unwrap();
        assert_eq!(taken(), None, "an old request");
        assert!(!request_file(&paths).exists());
    }
}
