//! Fortibyte: the suite's own data. The public site, and the version catalog that says which
//! version of each app is out and where its archive is for each system
//! (format `fortibyte-catalog-1`, `strumenti/catalogo/formato-catalogo.md` in the project).
//!
//! Everything read from the catalog is untrusted input: sizes are bounded, every archive must
//! carry its size and SHA-256, its link must point at the public repository's release downloads
//! (or, for a development catalog, at this computer), and its file name must name the version
//! and the system the catalog announces.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::platform::{Arch, Os, Platform};
use crate::release::{Asset, Release};
use crate::version::Version;

/// Public site for the optional Website button. Distribution is local.
pub const SITE: Option<&str> = None;

/// Where the version catalog is published: the `main` branch of the public repository, served by
/// GitHub without redirects. The host is fixed here; only a development catalog on this computer
/// can replace it (the desktop backend's `FORTIBYTE_CATALOG_URL`).
pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/HariSeldon343/fortibyte-suite/main/catalog/fortibyte-catalog.json";
/// The only catalog format this launcher reads.
pub const SCHEMA: &str = "fortibyte-catalog-1";
/// The largest catalog read.
pub const MAX_CATALOG_BYTES: usize = 1 << 20;
/// The largest archive downloaded.
pub const MAX_ARCHIVE_BYTES: u64 = 2 << 30;
/// Every archive of the published catalog is a file of a release of the public repository.
pub const RELEASE_DOWNLOADS: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/";
/// Release pages of the public repository.
pub const RELEASE_PAGES: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/";
/// What the launcher says instead of a release while Settings › Check for updates is off.
pub const CHECKS_OFF: &str = "Update checks are off. Turn on Check for updates in Settings to install or update apps.";

/// Whether `url` is a page of the public repository's releases ([`RELEASE_PAGES`]…) that may be
/// handed to the browser: a plain https link, with no `.` or `..` segment and no backslash.
pub fn release_page(url: &str) -> bool {
    url.len() > RELEASE_PAGES.len()
        && url.starts_with(RELEASE_PAGES)
        && crate::release::safe_web_link(url)
        && !url.contains('\\')
        && url[RELEASE_PAGES.len()..].split(['/', '?', '#']).all(|segment| segment != "." && segment != "..")
}

/// The catalog's `launcher` entry, checked: the version of Fortibyte Studio that is out, its
/// release page and its archive for each system. Where this copy can be replaced, the desktop
/// backend downloads the archive and restarts into it; elsewhere the UI offers the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherRelease {
    pub version: Version,
    /// A [`release_page`].
    pub release_url: String,
    /// Catalog key (`windows-x64`) → archive, checked like an app's. In an offer to the UI
    /// ([`Self::offer`]) only the archive this copy can be replaced with.
    pub archives: BTreeMap<String, Archive>,
}

impl LauncherRelease {
    /// What to offer a copy that can be replaced with the archive for the catalog key `key`
    /// (`None`: a copy that can't be).
    pub fn offer(mut self, key: Option<&str>) -> Self {
        self.archives.retain(|k, _| Some(k.as_str()) == key);
        self
    }

    /// Whether an [`Self::offer`] can be downloaded and put in place from the launcher.
    pub fn installs_here(&self) -> bool {
        !self.archives.is_empty()
    }
}

/// The launcher release to announce to a launcher at `current`: the catalog's, when it is newer
/// (SemVer precedence, build metadata aside).
pub fn launcher_update<'a>(catalog: &'a Catalog, current: &Version) -> Option<&'a LauncherRelease> {
    catalog.launcher.as_ref().filter(|launcher| crate::version::is_newer(&launcher.version, current))
}

/// The `launcher` entry, when its version is SemVer (without a leading `v`) and its release page is
/// a [`release_page`], with the archives that check out. Anything else in it is ignored, and so is
/// an entry that isn't readable.
fn launcher_entry(raw: &serde_json::Value, downloads: Downloads) -> Option<LauncherRelease> {
    let version = Version::parse(raw.get("version")?.as_str()?).ok()?;
    let release_url = raw.get("release_url")?.as_str()?;
    if !release_page(release_url) {
        return None;
    }
    let raw_archives = raw.get("archives").and_then(|archives| BTreeMap::<String, RawArchive>::deserialize(archives).ok()).unwrap_or_default();
    let archives = checked_archives(raw_archives, &version, downloads);
    Some(LauncherRelease { version, release_url: release_url.to_string(), archives })
}

/// The archives with a valid link, size and SHA-256 whose file name names `version` and its system
/// (`<name>-<version>-<key><ext>`); the others are left out.
fn checked_archives(raw: BTreeMap<String, RawArchive>, version: &Version, downloads: Downloads) -> BTreeMap<String, Archive> {
    let mut archives = BTreeMap::new();
    for (key, archive) in raw {
        if archive_extension(&key).is_none() {
            continue;
        }
        let (Some(url), Some(size), Some(sha256)) = (archive.url, archive.size, archive.sha256) else { continue };
        let Some(name) = file_name(&url).map(str::to_string) else { continue };
        if download_allowed(&url, downloads)
            && (1..=MAX_ARCHIVE_BYTES).contains(&size)
            && is_sha256(&sha256)
            && archive_name_fits(&name, version, &key)
        {
            archives.insert(key, Archive { url, name, size, sha256 });
        }
    }
    archives
}

/// The systems the suite is built for: the catalog's key and the archive's extension.
const PLATFORMS: [(&str, &str); 3] = [("windows-x64", ".zip"), ("linux-x64", ".tar.gz"), ("macos-arm64", ".zip")];

/// The catalog's key for `platform`, when the suite is built for it.
pub fn platform_key(platform: Platform) -> Option<&'static str> {
    match (platform.os, platform.arch) {
        (Os::Windows, Arch::X64) => Some("windows-x64"),
        (Os::Linux, Arch::X64) => Some("linux-x64"),
        (Os::MacOs, Arch::Arm64) => Some("macos-arm64"),
        _ => None,
    }
}

/// The extension of the archives for the catalog key `key` (`.zip`, `.tar.gz`).
pub fn archive_extension(key: &str) -> Option<&'static str> {
    PLATFORMS.iter().find(|(k, _)| *k == key).map(|(_, ext)| *ext)
}

/// One path segment made only of letters, digits, `.`, `-` and `_`, and not `.` or `..`.
fn safe_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment.len() <= 200
        && segment != "."
        && segment != ".."
        && segment.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// Where the archives of a catalog may be downloaded from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Downloads {
    /// The published catalog: only the public repository's release downloads.
    Published,
    /// A development catalog on this computer: also `http://127.0.0.1:<port>/…`.
    Loopback,
}

/// Whether an archive may be downloaded from `url`: `https://github.com/HariSeldon343/fortibyte-suite/releases/download/<tag>/<file>`,
/// or, for a development catalog, `http://127.0.0.1:<port>/<path>`. Every path segment is plain.
pub fn download_allowed(url: &str, downloads: Downloads) -> bool {
    if let Some(rest) = url.strip_prefix(RELEASE_DOWNLOADS) {
        let parts: Vec<&str> = rest.split('/').collect();
        return parts.len() == 2 && parts.iter().all(|part| safe_segment(part));
    }
    if downloads == Downloads::Loopback
        && let Some(rest) = url.strip_prefix("http://127.0.0.1:")
        && let Some((port, path)) = rest.split_once('/')
    {
        return port.parse::<u16>().is_ok_and(|p| p > 0) && !path.is_empty() && path.split('/').all(safe_segment);
    }
    false
}

/// The file name at the end of a download link.
pub fn file_name(url: &str) -> Option<&str> {
    url.rsplit('/').next().filter(|name| safe_segment(name))
}

/// Whether `name` is the archive of `version` for the catalog key `key`: `<name>-<version>-<key><ext>`,
/// for example `slidebyte-0.7.0-windows-x64.zip`.
pub fn archive_name_fits(name: &str, version: &Version, key: &str) -> bool {
    let Some(ext) = archive_extension(key) else { return false };
    let suffix = format!("-{version}-{key}{ext}");
    safe_segment(name) && name.len() > suffix.len() && name.ends_with(&suffix)
}

/// Whether `name` looks like a Fortibyte app archive for some system.
pub fn is_archive(name: &str) -> bool {
    PLATFORMS.iter().any(|(key, ext)| name.ends_with(&format!("-{key}{ext}")))
}

/// Whether `name` looks like a Fortibyte app archive for `platform`.
pub fn is_archive_for(name: &str, platform: Platform) -> bool {
    platform_key(platform)
        .and_then(|key| archive_extension(key).map(|ext| (key, ext)))
        .is_some_and(|(key, ext)| name.ends_with(&format!("-{key}{ext}")))
}

/// Whether `release` came from the Fortibyte catalog: it offers a Fortibyte app archive.
pub fn is_catalog_release(release: &Release) -> bool {
    release.assets.iter().any(|asset| is_archive(&asset.name))
}

/// The archive `release` offers for `platform`, with its checksum.
pub fn platform_asset(release: &Release, platform: Platform) -> Option<&Asset> {
    release.assets.iter().find(|asset| is_archive_for(&asset.name, platform) && asset.sha256.as_deref().is_some_and(is_sha256))
}

/// 64 lowercase hexadecimal digits.
pub fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What installing the offered version over a copy whose version is `installed` would be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing installed, or a copy whose version can't be read.
    Install,
    Update,
    /// The same version again.
    Reinstall,
    /// An older version than the one installed: never done.
    Downgrade,
}

/// [`Change`] for `offered` over `installed` (`None`: no version to compare with).
pub fn change(installed: Option<&Version>, offered: &Version) -> Change {
    match installed.map(|installed| crate::version::compare(offered, installed)) {
        None => Change::Install,
        Some(std::cmp::Ordering::Greater) => Change::Update,
        Some(std::cmp::Ordering::Equal) => Change::Reinstall,
        Some(std::cmp::Ordering::Less) => Change::Downgrade,
    }
}

/// One archive of an app, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archive {
    pub url: String,
    /// The file name at the end of `url`.
    pub name: String,
    pub size: u64,
    /// Lowercase hex.
    pub sha256: String,
}

/// One app of the catalog, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The app's folder in the suite (`pdfcraft`).
    pub id: String,
    /// The app's name, the content of its `.fortibyte-app` (`Pdfbyte`).
    pub name: String,
    pub version: Version,
    /// The release page, when it is one of the public repository's.
    pub release_url: Option<String>,
    /// Catalog key (`windows-x64`) → archive. A system missing here isn't offered the app.
    pub archives: BTreeMap<String, Archive>,
}

impl Entry {
    /// The entry as a release for `platform`: its one asset is the archive for that system, if the
    /// catalog has one.
    pub fn release(&self, platform: Option<Platform>) -> Release {
        let assets = platform
            .and_then(platform_key)
            .and_then(|key| self.archives.get(key))
            .map(|archive| Asset { name: archive.name.clone(), size: archive.size, url: archive.url.clone(), sha256: Some(archive.sha256.clone()) })
            .into_iter()
            .collect();
        Release {
            tag: format!("v{}", self.version),
            version: Some(self.version.clone()),
            name: format!("{} {}", self.name, self.version),
            published_at: None,
            html_url: self.release_url.clone().unwrap_or_default(),
            notes: String::new(),
            prerelease: !self.version.pre.is_empty(),
            assets,
        }
    }
}

/// The catalog, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    pub generated_at: Option<String>,
    /// Fortibyte Studio's own entry, when it is readable.
    pub launcher: Option<LauncherRelease>,
    pub apps: Vec<Entry>,
}

#[derive(Deserialize)]
struct RawCatalog {
    schema: String,
    #[serde(default)]
    generated_at: Option<String>,
    /// Read loosely: a launcher entry that isn't readable doesn't refuse the catalog.
    #[serde(default)]
    launcher: Option<serde_json::Value>,
    #[serde(default)]
    apps: Vec<RawEntry>,
}

#[derive(Deserialize)]
struct RawEntry {
    id: String,
    name: String,
    version: String,
    #[serde(default)]
    release_url: Option<String>,
    #[serde(default)]
    archives: BTreeMap<String, RawArchive>,
}

#[derive(Default, Deserialize)]
struct RawArchive {
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    sha256: Option<String>,
}

impl Catalog {
    /// The entry of the app with folder `id`.
    pub fn app(&self, id: &str) -> Option<&Entry> {
        self.apps.iter().find(|entry| entry.id == id)
    }

    /// Reads a catalog. The whole catalog is refused when it is too large, isn't JSON of this
    /// format, or names an app twice. An app with an unreadable id, name or version is left out;
    /// so is an archive without a valid link, size or SHA-256, or whose file name doesn't name the
    /// app's version and its system (`<name>-<version>-<key><ext>`).
    pub fn parse(bytes: &[u8], downloads: Downloads) -> Result<Self, String> {
        if bytes.len() > MAX_CATALOG_BYTES {
            return Err(format!("the version list is larger than {MAX_CATALOG_BYTES} bytes"));
        }
        let raw: RawCatalog = serde_json::from_slice(bytes).map_err(|e| format!("the version list isn't valid JSON ({e})"))?;
        if raw.schema != SCHEMA {
            return Err(format!("the version list has format {:?}, not {SCHEMA:?}", raw.schema.chars().take(40).collect::<String>()));
        }
        let launcher = raw.launcher.as_ref().and_then(|launcher| launcher_entry(launcher, downloads));
        let mut apps: Vec<Entry> = Vec::new();
        for entry in raw.apps {
            if apps.iter().any(|known| known.id == entry.id) {
                return Err(format!("the version list names {:?} twice", entry.id.chars().take(64).collect::<String>()));
            }
            if let Some(entry) = Self::entry(entry, downloads) {
                apps.push(entry);
            }
        }
        Ok(Self { generated_at: raw.generated_at.filter(|g| g.len() <= 64), launcher, apps })
    }

    fn entry(raw: RawEntry, downloads: Downloads) -> Option<Entry> {
        let id_ok = !raw.id.is_empty() && raw.id.len() <= 64 && raw.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        let name_ok = !raw.name.trim().is_empty() && raw.name.len() <= 64 && !raw.name.chars().any(char::is_control);
        // SemVer exactly, without a leading `v`.
        let version = Version::parse(&raw.version).ok()?;
        if !id_ok || !name_ok {
            return None;
        }
        let release_url = raw.release_url.filter(|url| url.starts_with(RELEASE_PAGES) && crate::release::safe_web_link(url));
        let archives = checked_archives(raw.archives, &version, downloads);
        Some(Entry { id: raw.id, name: raw.name, version, release_url, archives })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "1df60b45b72da7ab78ce5ae3e48b4ce502ae7dea3d5da03dd8e202736e75703c";

    fn catalog_json(apps: &str) -> String {
        format!(r#"{{"schema": "fortibyte-catalog-1", "generated_at": "2026-12-06T18:00:00Z", "launcher": {{"id": "craft-launcher"}}, "apps": [{apps}]}}"#)
    }

    fn slidebyte(version: &str, url: &str, size: u64, sha: &str) -> String {
        format!(
            r#"{{"id": "deckcraft", "name": "Slidebyte", "version": "{version}",
                "release_url": "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2026.12.06",
                "archives": {{"windows-x64": {{"url": "{url}", "size": {size}, "sha256": "{sha}"}}, "linux-x64": {{}}}}}}"#
        )
    }

    const WINDOWS: Platform = Platform { os: Os::Windows, arch: Arch::X64 };
    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };
    const MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };

    #[test]
    fn a_published_catalog_is_read_with_its_archives() {
        let url = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v2026.12.06/slidebyte-0.7.0-windows-x64.zip";
        let catalog = Catalog::parse(catalog_json(&slidebyte("0.7.0", url, 16_571_266, SHA)).as_bytes(), Downloads::Published).unwrap();
        assert_eq!(catalog.generated_at.as_deref(), Some("2026-12-06T18:00:00Z"));
        let entry = catalog.app("deckcraft").unwrap();
        assert_eq!((entry.name.as_str(), entry.version.to_string()), ("Slidebyte", "0.7.0".to_string()));
        assert_eq!(entry.release_url.as_deref(), Some("https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2026.12.06"));
        // An empty block means "not built for this system".
        assert_eq!(entry.archives.keys().collect::<Vec<_>>(), ["windows-x64"]);
        let archive = &entry.archives["windows-x64"];
        assert_eq!((archive.name.as_str(), archive.size, archive.sha256.as_str()), ("slidebyte-0.7.0-windows-x64.zip", 16_571_266, SHA));
        // As a release: one asset for the system asked about, none elsewhere.
        let release = entry.release(Some(WINDOWS));
        assert_eq!(release.version.as_ref().map(ToString::to_string).as_deref(), Some("0.7.0"));
        assert_eq!(release.assets.len(), 1);
        assert!(is_catalog_release(&release));
        assert_eq!(platform_asset(&release, WINDOWS).map(|a| a.url.as_str()), Some(url));
        assert!(platform_asset(&release, LINUX).is_none());
        assert!(entry.release(Some(LINUX)).assets.is_empty());
        assert!(catalog.app("pdfcraft").is_none());
    }

    #[test]
    fn a_catalog_of_another_format_or_too_large_or_naming_an_app_twice_is_refused() {
        assert!(Catalog::parse(b"not json", Downloads::Published).is_err());
        assert!(Catalog::parse(br#"{"schema": "fortibyte-catalog-2", "apps": []}"#, Downloads::Published).is_err());
        let big = vec![b' '; MAX_CATALOG_BYTES + 1];
        assert!(Catalog::parse(&big, Downloads::Published).unwrap_err().contains("larger"));
        let url = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/slidebyte-0.7.0-windows-x64.zip";
        let one = slidebyte("0.7.0", url, 10, SHA);
        assert!(Catalog::parse(catalog_json(&format!("{one}, {one}")).as_bytes(), Downloads::Published).unwrap_err().contains("twice"));
    }

    #[test]
    fn an_archive_is_kept_only_with_its_link_size_checksum_and_a_name_that_fits() {
        let ok = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/slidebyte-0.7.0-windows-x64.zip";
        let kept = |url: &str, size: u64, sha: &str, downloads: Downloads| {
            Catalog::parse(catalog_json(&slidebyte("0.7.0", url, size, sha)).as_bytes(), downloads).unwrap().apps[0].archives.contains_key("windows-x64")
        };
        assert!(kept(ok, 10, SHA, Downloads::Published));
        // Another host, another repository, a nested path, http.
        assert!(!kept("https://example.com/slidebyte-0.7.0-windows-x64.zip", 10, SHA, Downloads::Published));
        assert!(!kept("https://github.com/storytold/deckcraft/releases/download/v1/slidebyte-0.7.0-windows-x64.zip", 10, SHA, Downloads::Published));
        assert!(!kept("https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/x/slidebyte-0.7.0-windows-x64.zip", 10, SHA, Downloads::Published));
        assert!(!kept("https://github.com/HariSeldon343/fortibyte-suite/releases/download/../slidebyte-0.7.0-windows-x64.zip", 10, SHA, Downloads::Published));
        // A loopback link only in a development catalog.
        let local = "http://127.0.0.1:8123/files/slidebyte-0.7.0-windows-x64.zip";
        assert!(!kept(local, 10, SHA, Downloads::Published));
        assert!(kept(local, 10, SHA, Downloads::Loopback));
        assert!(!kept("http://localhost:8123/slidebyte-0.7.0-windows-x64.zip", 10, SHA, Downloads::Loopback));
        // Size and checksum.
        assert!(!kept(ok, 0, SHA, Downloads::Published));
        assert!(!kept(ok, MAX_ARCHIVE_BYTES + 1, SHA, Downloads::Published));
        assert!(!kept(ok, 10, &SHA.to_uppercase(), Downloads::Published));
        assert!(!kept(ok, 10, &SHA[1..], Downloads::Published));
        // The file name must name the announced version and the system.
        assert!(!kept("https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/slidebyte-0.6.0-windows-x64.zip", 10, SHA, Downloads::Published));
        assert!(!kept("https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/slidebyte-0.7.0-linux-x64.tar.gz", 10, SHA, Downloads::Published));
    }

    #[test]
    fn an_app_with_an_unreadable_id_or_version_is_left_out() {
        let url = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/slidebyte-0.7.0-windows-x64.zip";
        for bad in ["v0.7.0", "0.7", "seven"] {
            let catalog = Catalog::parse(catalog_json(&slidebyte(bad, url, 10, SHA)).as_bytes(), Downloads::Published).unwrap();
            assert!(catalog.apps.is_empty(), "{bad}");
        }
        let bad_id = slidebyte("0.7.0", url, 10, SHA).replace("\"deckcraft\"", "\"../deckcraft\"");
        assert!(Catalog::parse(catalog_json(&bad_id).as_bytes(), Downloads::Published).unwrap().apps.is_empty());
    }

    #[test]
    fn versions_compare_as_semver() {
        let v = |text: &str| Version::parse(text).unwrap();
        assert_eq!(change(None, &v("0.7.0")), Change::Install);
        assert_eq!(change(Some(&v("0.7.0")), &v("0.7.1")), Change::Update);
        assert_eq!(change(Some(&v("0.7.0")), &v("0.10.0")), Change::Update);
        assert_eq!(change(Some(&v("0.7.0")), &v("0.7.0")), Change::Reinstall);
        assert_eq!(change(Some(&v("0.22.1")), &v("0.22.0")), Change::Downgrade);
        assert_eq!(change(Some(&v("1.0.0")), &v("1.0.0-rc.1")), Change::Downgrade);
        assert_eq!(change(Some(&v("1.0.0-rc.1")), &v("1.0.0")), Change::Update);
    }

    #[test]
    fn archive_names_belong_to_one_system() {
        assert_eq!(platform_key(WINDOWS), Some("windows-x64"));
        assert_eq!(platform_key(LINUX), Some("linux-x64"));
        assert_eq!(platform_key(MAC), Some("macos-arm64"));
        assert_eq!(platform_key(Platform { os: Os::MacOs, arch: Arch::X64 }), None);
        assert!(is_archive_for("pdfbyte-0.22.1-windows-x64.zip", WINDOWS));
        assert!(is_archive_for("pdfbyte-0.22.1-linux-x64.tar.gz", LINUX));
        assert!(is_archive_for("pdfbyte-0.22.1-macos-arm64.zip", MAC));
        assert!(!is_archive_for("pdfbyte-0.22.1-windows-x64.zip", MAC));
        // The original launcher's names are not Fortibyte archives.
        for upstream in ["photocraft-0.5.0-windows-x64.msi", "photocraft-0.5.0-windows-x64-portable.zip", "photocraft-0.5.0-linux-x86_64.tar.gz"] {
            assert!(!is_archive(upstream), "{upstream}");
        }
    }

    const LAUNCHER_PAGE: &str = "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2027.01.01";

    fn with_launcher(launcher: &str) -> Catalog {
        let json = format!(r#"{{"schema": "fortibyte-catalog-1", "launcher": {launcher}, "apps": []}}"#);
        Catalog::parse(json.as_bytes(), Downloads::Published).unwrap()
    }

    fn launcher(version: &str, release_url: &str) -> Catalog {
        // JSON spells a backslash `\\`.
        let release_url = release_url.replace('\\', r"\\");
        with_launcher(&format!(
            r#"{{"id": "craft-launcher", "name": "Fortibyte Studio", "version": "{version}", "release_url": "{release_url}", "archives": {{}}}}"#
        ))
    }

    #[test]
    fn the_launcher_is_announced_only_at_a_newer_version_with_its_release_page() {
        let current = Version::parse("0.21.0").unwrap();
        let announced = |catalog: &Catalog| launcher_update(catalog, &current).map(|l| (l.version.to_string(), l.release_url.clone()));
        assert_eq!(announced(&launcher("99.0.0", LAUNCHER_PAGE)), Some(("99.0.0".to_string(), LAUNCHER_PAGE.to_string())));
        assert!(announced(&launcher("0.21.1", LAUNCHER_PAGE)).is_some());
        assert!(announced(&launcher("0.22.0-rc.1", LAUNCHER_PAGE)).is_some());
        // The same version (build metadata aside), an older one, a pre-release of this one.
        for version in ["0.21.0", "0.21.0+build.7", "0.20.4", "0.21.0-rc.1"] {
            assert_eq!(announced(&launcher(version, LAUNCHER_PAGE)), None, "{version}");
        }
    }

    #[test]
    fn the_launchers_archives_are_checked_like_an_apps_and_offered_only_where_they_fit() {
        let read = |url: &str, downloads: Downloads| {
            let json = format!(
                r#"{{"schema": "fortibyte-catalog-1", "apps": [], "launcher": {{"version": "99.0.0", "release_url": "{LAUNCHER_PAGE}", "archives": {{
                    "windows-x64": {{"url": "{url}", "size": 10, "sha256": "{SHA}"}}, "linux-x64": {{}}}}}}}}"#
            );
            Catalog::parse(json.as_bytes(), downloads).unwrap().launcher.unwrap()
        };
        let good = "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/fortibyte-studio-99.0.0-windows-x64.zip";
        let release = read(good, Downloads::Published);
        assert_eq!(release.archives.keys().collect::<Vec<_>>(), ["windows-x64"]);
        assert_eq!(release.archives["windows-x64"].name, "fortibyte-studio-99.0.0-windows-x64.zip");
        assert!(release.clone().offer(Some("windows-x64")).installs_here());
        // Not for another system, nor for a copy that can't be replaced.
        assert!(!release.clone().offer(Some("linux-x64")).installs_here());
        assert!(!release.offer(None).installs_here());
        // Another host, another version, a development link: announced, with nothing to download.
        for bad in [
            "https://example.com/fortibyte-studio-99.0.0-windows-x64.zip",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/download/v1/fortibyte-studio-98.0.0-windows-x64.zip",
            "http://127.0.0.1:8123/fortibyte-studio-99.0.0-windows-x64.zip",
        ] {
            assert!(read(bad, Downloads::Published).archives.is_empty(), "{bad}");
        }
        assert!(!read("http://127.0.0.1:8123/fortibyte-studio-99.0.0-windows-x64.zip", Downloads::Loopback).archives.is_empty());
    }

    #[test]
    fn a_launcher_entry_without_semver_or_with_a_page_elsewhere_is_ignored() {
        assert_eq!(launcher("99.0.0", LAUNCHER_PAGE).launcher.map(|l| l.version.to_string()).as_deref(), Some("99.0.0"));
        for version in ["v99.0.0", "99.0", "99", "latest", ""] {
            assert_eq!(launcher(version, LAUNCHER_PAGE).launcher, None, "{version}");
        }
        for page in [
            "https://github.com/HariSeldon343/fortibyte-suite/releases/",
            "https://github.com/HariSeldon343/fortibyte-suite/issues/1",
            "https://github.com/HariSeldon343/fortibyte-suite-copy/releases/tag/v99.0.0",
            "https://github.com/someone-else/fortibyte-suite/releases/tag/v99.0.0",
            "https://example.com/HariSeldon343/fortibyte-suite/releases/tag/v99.0.0",
            "http://github.com/HariSeldon343/fortibyte-suite/releases/tag/v99.0.0",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/../../other/releases/tag/v99.0.0",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v99 0",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v99;calc",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/tag\\v99",
        ] {
            assert_eq!(launcher("99.0.0", page).launcher, None, "{page}");
            assert!(!release_page(page), "{page}");
        }
        assert!(release_page(LAUNCHER_PAGE));
        assert!(release_page("https://github.com/HariSeldon343/fortibyte-suite/releases/latest"));
        // An unreadable entry, or none, leaves the rest of the catalog as it is.
        for entry in ["null", "5", r#""99.0.0""#, r#"{"version": 99}"#, r#"{"version": "99.0.0"}"#, r#"{"release_url": 7, "version": "99.0.0"}"#] {
            let catalog = with_launcher(entry);
            assert_eq!(catalog.launcher, None, "{entry}");
        }
        let without = Catalog::parse(br#"{"schema": "fortibyte-catalog-1", "apps": []}"#, Downloads::Published).unwrap();
        assert_eq!(without.launcher, None);
    }
}
