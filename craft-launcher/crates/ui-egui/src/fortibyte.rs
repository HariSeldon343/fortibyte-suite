//! Fortibyte: the settings of a backend that installs the version catalog's apps in the suite
//! folder ([`Backend::suite_folder`](artcraft_launcher_core::protocol::Backend::suite_folder)): the
//! Check for updates switch and the install folder.
//!
//! These strings are in English, like the rest of the launcher, and in the fork's Italian catalog
//! (`i18n/it.tsv`); the other languages show them in English. The switch keeps the plain
//! "Check for updates" of every catalog, with its own Italian name ("settings" context).

use egui::{RichText, Ui};

use crate::app::LauncherUi;
use crate::i18n::{current, t, tr_ctx};
use crate::theme::Tokens;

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
}

#[cfg(test)]
mod tests {
    use crate::i18n::{Lang, has, message, tr_ctx};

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
        assert!(literals.len() >= 3, "{literals:?}");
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
            "Pdfbyte installed: 0.22.1",
            "Pdfbyte updated to 0.22.1",
            "Pdfbyte was removed",
            "Pdfbyte is running. Quit it, then try again.",
        ] {
            assert_ne!(message(Lang::IT, english), english, "no Italian for {english:?}");
        }
    }
}
