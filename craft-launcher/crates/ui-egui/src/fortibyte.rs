//! Fortibyte: the settings of a backend that installs the version catalog's apps in the suite
//! folder ([`Backend::suite_folder`](artcraft_launcher_core::protocol::Backend::suite_folder)): the
//! Check for updates switch and the install folder. The announcement of a newer Fortibyte Studio,
//! which updates itself where it can and otherwise opens its release page. And the update an app
//! of the suite asks for from its own notice.
//!
//! These strings are in English, like the rest of the launcher, and in the fork's Italian catalog
//! (`i18n/it.tsv`); the other languages show them in English. The switch keeps the plain
//! "Check for updates" of every catalog, with its own Italian name ("settings" context).

use artcraft_launcher_core::fortibyte::{LauncherRelease, release_page};
use artcraft_launcher_core::protocol::Command;
use artcraft_launcher_core::status::AppStatus;
use egui::{Color32, RichText, Stroke, Ui};

use crate::app::LauncherUi;
use crate::i18n::{current, fmt, t, tr_ctx};
use crate::theme::{self, Tokens, tint};
use crate::widgets::{self, Kind};

/// The context of the switch's own Italian name, "Controlla gli aggiornamenti".
const SWITCH_CONTEXT: &str = "settings";

fn note(ui: &mut Ui, text: &str) {
    let tokens = Tokens::get(ui.ctx());
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(tokens.muted)).wrap());
}

impl LauncherUi {
    /// Settings › Updates: the switch for the version catalog. Off, the launcher never reads it,
    /// installs and updates nothing, and the apps are told not to look either.
    pub(crate) fn fortibyte_update_switch(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.settings.check_updates, tr_ctx(current(), SWITCH_CONTEXT, "Check for updates"));
        note(
            ui,
            t("Fortibyte Studio reads the list of versions when it starts and then every 6 hours. When this is off, it never connects to it, and the apps don't either."),
        );
    }

    /// Settings › Install folder: where apps go, which is not a choice here.
    pub(crate) fn fortibyte_install_folder(&mut self, ui: &mut Ui, folder: &str) {
        crate::sheet::panel(ui, t("Install folder"), |ui| {
            ui.add(egui::Label::new(RichText::new(folder).monospace()).wrap());
            note(
                ui,
                t("Apps are installed and updated in the suite folder, beside Fortibyte Studio. It must be a folder you can write to: Fortibyte Studio never asks for administrator rights."),
            );
        });
    }

    /// The newer Fortibyte Studio to announce: the catalog's, while Check for updates is on, with a
    /// release page of the public repository, unless Dismiss closed it since the launcher started.
    pub(crate) fn fortibyte_launcher_offer(&self) -> Option<&LauncherRelease> {
        self.fortibyte_launcher.as_ref().filter(|offer| {
            self.settings.check_updates
                && release_page(&offer.release_url)
                && self.fortibyte_launcher_dismissed.as_ref() != Some(&offer.version)
        })
    }

    /// A banner over the toolbar, "Fortibyte Studio X is available.", with Dismiss and Update and
    /// restart, which downloads it and puts it in place, or, where this copy can't be replaced,
    /// Download, which opens the release page in the browser. Returns whether it is shown.
    pub(crate) fn fortibyte_launcher_banner(&mut self, ui: &mut Ui, tokens: &Tokens) -> bool {
        let Some(offer) = self.fortibyte_launcher_offer().cloned() else { return false };
        egui::Frame::new()
            .fill(tint(tokens.accent, if tokens.dark { 0.10 } else { 0.07 }))
            .stroke(Stroke::new(1.0, tint(tokens.accent, 0.6)))
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    widgets::tag(ui, tl!("New version"), tokens.accent, Color32::WHITE);
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(fmt(tl!("Fortibyte Studio {version} is available."), &[("version", &offer.version.to_string())]))
                            .family(theme::medium())
                            .color(tokens.ink_strong),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.launcher_progress(ui, tokens) {
                            return;
                        }
                        if widgets::glyph_button(ui, widgets::Glyph::Close, tl!("Dismiss")).clicked() {
                            self.fortibyte_launcher_dismissed = Some(offer.version.clone());
                        }
                        if offer.installs_here() {
                            if widgets::button(ui, tl!("Update and restart"), Kind::Primary, 0.0)
                                .on_hover_text(tl!("Downloads the new version, replaces this one and opens it again"))
                                .clicked()
                            {
                                self.act_command(Command::UpdateLauncher);
                            }
                        } else if widgets::button(ui, tl!("Download"), Kind::Primary, 0.0)
                            .on_hover_text(tl!("Opens the release page in your browser."))
                            .clicked()
                        {
                            open_release_page(ui.ctx(), &offer.release_url);
                        }
                        ui.add_space(8.0);
                    });
                });
            });
        true
    }

    /// An app of the suite asked for its own update (its notice starts Fortibyte Studio with
    /// `--update <id>`): looks for updates now, then [`Self::settle_update_request`].
    pub fn update_app(&mut self, id: &str) {
        self.update_asked = Some(UpdateAsked { app: id.to_string(), give_up_at: None });
        self.send(Command::CheckForUpdates { force: true });
    }

    /// Once the check that followed the request is done: updates the app and opens it again, or
    /// says why not. The backend may say a moment later that the app can be updated.
    pub(crate) fn settle_update_request(&mut self, ctx: &egui::Context) {
        let Some(UpdateAsked { app, give_up_at: Some(give_up_at) }) = self.update_asked.clone() else { return };
        let Some((status, busy, name)) = self.entry(&app).map(|e| (e.status(self.platform, self.caps.manage_apps), e.job.is_some(), e.app.name)) else {
            self.update_asked = None;
            return;
        };
        if status == AppStatus::UpdateAvailable {
            self.update_asked = None;
            if !busy {
                self.toast(fmt(tl!("Updating {app}. Save your work and close it: it opens again when it's ready."), &[("app", name)]), false);
                self.send(Command::UpdateAndOpen { app });
            }
        } else if self.backend.now() >= give_up_at {
            self.update_asked = None;
            match self.entry(&app).and_then(|e| e.failure().map(str::to_string)) {
                Some(why) => self.toast(why, true),
                None => self.toast(fmt(tl!("There is no update of {app} to install."), &[("app", name)]), false),
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

/// An app that asked for its own update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UpdateAsked {
    pub app: String,
    /// Set when the check is done (Unix seconds): until then the update may still turn up.
    pub give_up_at: Option<i64>,
}

/// Opens `url` in the browser when it is a release page of the public repository
/// ([`release_page`]); anything else is logged and dropped.
pub(crate) fn open_release_page(ctx: &egui::Context, url: &str) {
    if release_page(url) {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    } else {
        // Debug-format so control characters in a hostile URL cannot forge a log line.
        log::warn!("refusing to open a page outside the releases: {url:?}");
    }
}

#[cfg(test)]
mod tests {
    use crate::i18n::{Lang, has, message, tr_ctx};

    /// The URLs a frame that calls [`super::open_release_page`] with `url` asks to open.
    fn opened(url: &str) -> Vec<String> {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| super::open_release_page(ui.ctx(), url));
        output.textures_delta.clear();
        output
            .platform_output
            .commands
            .into_iter()
            .filter_map(|command| match command {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect()
    }

    /// Only a release page of the public repository reaches the browser.
    #[test]
    fn only_a_release_page_is_opened() {
        let page = "https://github.com/HariSeldon343/fortibyte-suite/releases/tag/v2027.01.01";
        assert_eq!(opened(page), [page]);
        for elsewhere in [
            "https://example.com/fortibyte-studio-99.0.0.zip",
            "https://github.com/HariSeldon343/fortibyte-suite/issues/1",
            "https://github.com/HariSeldon343/fortibyte-suite/releases/../../other/releases/tag/v99.0.0",
            "file:///C:/Windows/System32/calc.exe",
        ] {
            assert!(opened(elsewhere).is_empty(), "{elsewhere}");
        }
    }

    /// Every literal this file looks up, and every message the suite folder installs send, read in
    /// Italian.
    #[test]
    fn the_italian_catalog_covers_the_suite_folder_strings() {
        let source = include_str!("fortibyte.rs");
        let mut literals = Vec::new();
        for (i, _) in source.match_indices("t(\"") {
            if source[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            let start = i + 3;
            if let Some(len) = source[start..].find('"') {
                literals.push(&source[start..start + len]);
            }
        }
        for (i, _) in source.match_indices("tl!(\"") {
            let start = i + 5;
            if let Some(len) = source[start..].find('"') {
                literals.push(&source[start..start + len]);
            }
        }
        assert!(literals.len() >= 8, "{literals:?}");
        assert!(literals.contains(&"Opens the release page in your browser."), "{literals:?}");
        let missing: Vec<_> = literals.iter().filter(|l| !has(Lang::IT, l)).collect();
        assert!(missing.is_empty(), "missing in it.tsv: {missing:#?}");
        assert_eq!(tr_ctx(Lang::IT, "settings", "Check for updates"), "Controlla gli aggiornamenti");
        // Other languages keep their own word for the same English.
        assert_eq!(tr_ctx(Lang::EN, "settings", "Check for updates"), "Check for updates");

        // Messages from the desktop backend (crates/native/src/fortibyte_suite.rs), as they arrive.
        for english in [
            artcraft_launcher_core::fortibyte::CHECKS_OFF,
            "The version list couldn't be read: couldn't reach raw.githubusercontent.com (timeout)",
            "The version list isn't published yet.",
            "Pdfbyte isn't offered for this system in the version list.",
            "Fortibyte Studio can't write to C:\\Program Files\\Fortibyte, so it can't install apps there. Move the suite to a folder of yours.",
            "The version list offers Pdfbyte 0.22.0, older than the installed 0.22.1: nothing was changed.",
            "Couldn't download Pdfbyte: the file is no longer on the release page",
            "The download of Pdfbyte doesn't match the size or SHA-256 in the version list, so it wasn't installed.",
            "Couldn't prepare the installation of Pdfbyte: access denied",
            "The archive of Pdfbyte has something outside its pdfcraft folder, so it wasn't installed.",
            "The archive of Pdfbyte has a link or an unsafe path, so it wasn't installed.",
            "The archive of Pdfbyte is too large or has too many files, so it wasn't installed.",
            "The archive of Pdfbyte couldn't be read (invalid zip), so it wasn't installed.",
            "The archive of Pdfbyte doesn't hold version 0.22.1 of the app, so it wasn't installed.",
            "Couldn't put the new Pdfbyte in place: couldn't move the old copy aside (access denied)",
            "Pdfbyte isn't in the suite folder, so there is nothing to remove.",
            "C:\\Suite\\pdfcraft isn't a folder of Pdfbyte, so it wasn't removed.",
            "Couldn't remove Pdfbyte (access denied). Quit it if it is open, then try again.",
            "The suite folder couldn't be found.",
            "The new Fortibyte Studio doesn't start here (couldn't start Fortibyte Studio), so this one stays.",
            "this copy of Fortibyte Studio can't update itself; download the new version instead",
            "Pdfbyte installed: 0.22.1",
            "Pdfbyte updated to 0.22.1",
            "Pdfbyte was removed",
            "Pdfbyte is running. Quit it, then try again.",
        ] {
            assert_ne!(message(Lang::IT, english), english, "no Italian for {english:?}");
        }
    }
}
