//! Fortibyte: making an app of the suite the system's default for its file types, when the person
//! asks for it. The apps are unpacked folders, so no installer has told the system about them.
//!
//! - **Windows** lets no program choose the defaults. The app is registered for this account only
//!   (`HKCU`), then Settings › Default apps opens on its page, where the person confirms.
//! - **Linux**: a desktop entry for this account, then `xdg-mime default`.
//! - **macOS**: not offered. The apps there are plain programs, and only a bundle can own files.
//!
//! Removing an app takes its registration away.

#![cfg_attr(not(any(windows, target_os = "linux")), allow(dead_code, unused_imports, unused_variables))]

use std::path::Path;

use artcraft_launcher_core::{CraftApp, file_types};

/// Whether this system lets Fortibyte Studio offer it.
pub fn available() -> bool {
    cfg!(windows) || (cfg!(target_os = "linux") && !crate::process::in_sandbox())
}

/// Registers the program `exe` of `app` for its file types and makes it the default, or opens the
/// settings where the person does. `Ok(true)` when it already is the default on return.
pub fn make(app: &CraftApp, exe: &Path) -> Result<bool, String> {
    if file_types::of(app.id).is_empty() {
        return Err(format!("{} has no file types", app.name));
    }
    if !exe.is_file() {
        return Err(format!("{} isn't installed", app.name));
    }
    #[cfg(windows)]
    {
        let user = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        windows::register(&user, app, exe).map_err(|e| format!("Couldn't tell Windows about {}: {e}", app.name))?;
        crate::process::open_settings_page(&windows::settings_page(app))?;
        Ok(false)
    }
    #[cfg(target_os = "linux")]
    {
        linux::make(app, exe)?;
        Ok(true)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Err("This system doesn't let Fortibyte Studio change the default app.".into())
    }
}

/// Takes the registration of a removed app away. Nothing to take away is fine.
pub fn forget(app: &CraftApp) {
    #[cfg(windows)]
    windows::unregister(&winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER), app);
    #[cfg(target_os = "linux")]
    linux::forget(app);
}

#[cfg(windows)]
mod windows {
    use std::path::Path;

    use artcraft_launcher_core::{CraftApp, file_types};
    use winreg::RegKey;
    use winreg::enums::{KEY_READ, KEY_WRITE};

    const REGISTERED: &str = r"Software\RegisteredApplications";

    /// The suite's uninstaller (packaging/windows/fortibyte-studio.iss) clears these same keys.
    fn app_key(app: &CraftApp) -> String {
        format!(r"Software\Fortibyte\Apps\{}", app.id)
    }

    fn prog_id(app: &CraftApp) -> String {
        format!("Fortibyte.{}", app.id)
    }

    /// Settings › Default apps on the app's own page (Windows 10 shows the list of apps instead).
    pub fn settings_page(app: &CraftApp) -> String {
        format!("ms-settings:defaultapps?registeredAppUser={}", app.name.replace(' ', "%20"))
    }

    pub fn register(user: &RegKey, app: &CraftApp, exe: &Path) -> std::io::Result<()> {
        let exe = exe.to_str().ok_or_else(|| std::io::Error::other("its folder has a name Windows can't write here"))?;
        let icon = format!("\"{exe}\",0");
        let class = user.create_subkey(format!(r"Software\Classes\{}", prog_id(app)))?.0;
        class.set_value("", &app.name)?;
        class.create_subkey("DefaultIcon")?.0.set_value("", &icon)?;
        class.create_subkey(r"shell\open\command")?.0.set_value("", &format!("\"{exe}\" \"%1\""))?;
        let capabilities = user.create_subkey(format!(r"{}\Capabilities", app_key(app)))?.0;
        capabilities.set_value("ApplicationName", &app.name)?;
        capabilities.set_value("ApplicationDescription", &app.tagline)?;
        capabilities.set_value("ApplicationIcon", &icon)?;
        let types = capabilities.create_subkey("FileAssociations")?.0;
        for (ext, _) in file_types::of(app.id) {
            types.set_value(format!(".{ext}"), &prog_id(app))?;
            user.create_subkey(format!(r"Software\Classes\.{ext}\OpenWithProgids"))?.0.set_value(prog_id(app), &"")?;
        }
        user.create_subkey(REGISTERED)?.0.set_value(app.name, &format!(r"{}\Capabilities", app_key(app)))
    }

    pub fn unregister(user: &RegKey, app: &CraftApp) {
        if let Ok(registered) = user.open_subkey_with_flags(REGISTERED, KEY_READ | KEY_WRITE)
            && registered.get_value::<String, _>(app.name).is_ok_and(|v| v == format!(r"{}\Capabilities", app_key(app)))
        {
            let _ = registered.delete_value(app.name);
        }
        for (ext, _) in file_types::of(app.id) {
            if let Ok(with) = user.open_subkey_with_flags(format!(r"Software\Classes\.{ext}\OpenWithProgids"), KEY_WRITE) {
                let _ = with.delete_value(prog_id(app));
            }
        }
        let _ = user.delete_subkey_all(format!(r"Software\Classes\{}", prog_id(app)));
        let _ = user.delete_subkey_all(app_key(app));
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A scratch place in the registry, removed at the end: the real one isn't touched.
        struct Scratch(String, RegKey);

        impl Scratch {
            fn new() -> Self {
                let path = format!(r"Software\FortibyteStudioTest-{}", std::process::id());
                let key = RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(&path).unwrap().0;
                Self(path, key)
            }
        }

        impl Drop for Scratch {
            fn drop(&mut self) {
                let _ = RegKey::predef(winreg::enums::HKEY_CURRENT_USER).delete_subkey_all(&self.0);
            }
        }

        fn text(key: &RegKey, path: &str, name: &str) -> Option<String> {
            key.open_subkey(path).ok()?.get_value(name).ok()
        }

        #[test]
        fn an_app_is_registered_for_its_types_and_leaves_nothing_behind() {
            let scratch = Scratch::new();
            let user = &scratch.1;
            let pdf = CraftApp::by_id("pdfcraft").unwrap();
            user.create_subkey(r"Software\Classes\.pdf\OpenWithProgids").unwrap().0.set_value("Another.App", &"").unwrap();
            register(user, pdf, Path::new(r"C:\Suite di prova\pdfcraft\pdfcraft.exe")).unwrap();
            let command = r"Software\Classes\Fortibyte.pdfcraft\shell\open\command";
            assert_eq!(text(user, command, "").as_deref(), Some(r#""C:\Suite di prova\pdfcraft\pdfcraft.exe" "%1""#));
            let capabilities = r"Software\Fortibyte\Apps\pdfcraft\Capabilities";
            assert_eq!(text(user, REGISTERED, pdf.name).as_deref(), Some(capabilities));
            assert_eq!(text(user, &format!(r"{capabilities}\FileAssociations"), ".pdf").as_deref(), Some("Fortibyte.pdfcraft"));
            assert!(text(user, r"Software\Classes\.pdf\OpenWithProgids", "Fortibyte.pdfcraft").is_some());
            unregister(user, pdf);
            unregister(user, pdf);
            assert!(text(user, command, "").is_none());
            assert!(text(user, REGISTERED, pdf.name).is_none());
            assert!(user.open_subkey(capabilities).is_err());
            assert!(text(user, r"Software\Classes\.pdf\OpenWithProgids", "Fortibyte.pdfcraft").is_none());
            assert!(text(user, r"Software\Classes\.pdf\OpenWithProgids", "Another.App").is_some(), "another app's entry stays");
        }

        #[test]
        fn the_settings_page_is_the_apps_own() {
            assert_eq!(settings_page(CraftApp::by_id("pdfcraft").unwrap()), "ms-settings:defaultapps?registeredAppUser=Pdfbyte");
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use artcraft_launcher_core::{CraftApp, file_types};

    use crate::desktop_entry;

    fn entry_name(app: &CraftApp) -> String {
        format!("{}.desktop", app.bundle_id())
    }

    fn entry_path(app: &CraftApp) -> Option<PathBuf> {
        Some(dirs::data_dir()?.join("applications").join(entry_name(app)))
    }

    /// The menu entry with the app's file types.
    pub fn entry(app: &CraftApp, exe: &Path) -> Option<String> {
        let mut text = desktop_entry::render(app, exe, false)?;
        // xdg-mime up to 1.1 doesn't read the quotes: it takes the program for missing, and answers
        // with another app. A path that needs none goes without.
        let path = exe.to_str()?;
        if path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)) {
            text = text.replacen(&format!("Exec=\"{path}\""), &format!("Exec={path}"), 1);
        }
        text.push_str("MimeType=");
        for (_, mime) in file_types::of(app.id) {
            text.push_str(mime);
            text.push(';');
        }
        text.push('\n');
        Some(text)
    }

    pub fn make(app: &CraftApp, exe: &Path) -> Result<(), String> {
        let path = entry_path(app).ok_or("no per-user data folder on this system")?;
        let text = entry(app, exe).ok_or("the suite's folder has a name a menu entry can't hold")?;
        if std::fs::read_to_string(&path).is_ok_and(|old| !desktop_entry::is_ours(&old)) {
            return Err(format!("{} is another program's menu entry", path.display()));
        }
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(|e| e.to_string())?;
        std::fs::write(&path, text).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
        let name = entry_name(app);
        let mut args = vec!["default", name.as_str()];
        args.extend(file_types::of(app.id).iter().map(|(_, mime)| *mime));
        crate::process::run("xdg-mime", &args, Duration::from_secs(15)).map(|_| ())
    }

    pub fn forget(app: &CraftApp) {
        if let Some(path) = entry_path(app)
            && std::fs::read_to_string(&path).is_ok_and(|text| desktop_entry::is_ours(&text))
        {
            let _ = std::fs::remove_file(path);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_entry_opens_the_apps_files_with_its_program() {
            let text = entry(CraftApp::by_id("pdfcraft").unwrap(), Path::new("/home/a b/suite/pdfcraft/pdfcraft")).unwrap();
            assert!(text.contains("Exec=\"/home/a b/suite/pdfcraft/pdfcraft\" %F\n"), "{text}");
            assert!(text.ends_with("MimeType=application/pdf;\n"), "{text}");
            assert!(desktop_entry::is_ours(&text));
            let text = entry(CraftApp::by_id("pdfcraft").unwrap(), Path::new("/home/a/.local/share/fortibyte-suite/pdfcraft/pdfcraft")).unwrap();
            assert!(text.contains("
Exec=/home/a/.local/share/fortibyte-suite/pdfcraft/pdfcraft %F
"), "{text}");
        }
    }
}
