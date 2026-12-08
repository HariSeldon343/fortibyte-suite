//! Help menu: community and project links (the frontend opens `Event::OpenUrl`).
//!
//! Fortibyte fork: the commands that opened storytold's website, community, documentation, repository,
//! feedback page and other apps are gone; In-App Tutorials stays. Check for Updates and the check at
//! start's preference are the interface's (`updates_ui.rs` in effectcraft-ui-egui): the Fortibyte
//! catalog, a notice with Download, nothing installed.

use super::{CommandSpec, always};
use crate::cmd;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("help.inAppTutorials", "In-App Tutorials...", ["Help"], None, "{} → the Home screen's Learn tab", always, |s, p| super::frontend(
            s,
            "help.inAppTutorials",
            p
        )),
        cmd!("help.checkForUpdates", "Check for Updates...", ["Help"], None, "{} → asks the Fortibyte catalog; the answer shows in a notice", always, |s, p| {
            super::frontend(s, "help.checkForUpdates", p)
        }),
        cmd!(
            "help.checkForUpdatesAtStart",
            "Check for updates when Effettobyte starts",
            ["Help"],
            None,
            "{on?} → the check at start, from the next start (a toggle without `on`)",
            always,
            |s, p| super::frontend(s, "help.checkForUpdatesAtStart", p)
        ),
    ]
}
