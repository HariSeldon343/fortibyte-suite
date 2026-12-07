//! Software updates on the desktop, through `fortibyte-update`: the check at start (at most once a
//! day, and only while Help > "Check for updates when Materiabyte starts" is ticked), Help > Check
//! for updates, and a notice in a corner of the window with Download, which opens the release page
//! in the browser. Nothing is downloaded or installed: craft-update's installer stays off in this
//! edition, and the notice leaves the window working

use crate::MaterialCraftApp;

/// Materiabyte in the Fortibyte catalog
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "materialcraft", name: "Materiabyte", version: materialcraft_engine::VERSION };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it
    notice: fortibyte_update::Notice,
    check_requested: bool,
    /// The context of the last frame, to wake the UI when a check is queued between frames
    repaint: Option<egui::Context>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self { notice: fortibyte_update::Notice::new(CATALOG_APP), check_requested: false, repaint: None }
    }
}

/// The updater's words in the interface language (English where the catalog has no row)
pub fn translate(text: &str, args: &[(&str, &str)]) -> String {
    craft_update::translate::fill(crate::i18n::tr(text), args)
}

impl MaterialCraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to
    pub fn set_startup_update_check(&mut self, on: bool) {
        let settings = self.updates_rt.notice.settings().cloned().unwrap_or_else(fortibyte_update::Settings::from_env);
        self.updates_rt.notice.enable(settings, on);
    }

    /// Reads the catalog with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder)
    pub fn set_update_settings(&mut self, settings: fortibyte_update::Settings) {
        let at_start = self.updates_rt.notice.checks_at_start();
        self.updates_rt.notice.enable(settings, at_start);
    }

    /// What the update notice shows, if it is open
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help > "Check for updates when Materiabyte starts": the preference, on by default
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`)
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

/// Help > Check for updates: the next frame asks the catalog; the notice shows the answer
pub(crate) fn check(app: &mut MaterialCraftApp) {
    app.updates_rt.check_requested = true;
    if let Some(ctx) = &app.updates_rt.repaint {
        ctx.request_repaint();
    }
}

/// The notice is not modal: shortcuts and menus keep working behind it
pub(crate) fn blocks_input(_app: &MaterialCraftApp) -> bool {
    false
}

/// Repaints when a check's thread has its answer
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Each frame: a requested check, the check at start on the first frame, and the answers
pub(crate) fn tick(app: &mut MaterialCraftApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    rt.repaint = Some(ctx.clone());
    if std::mem::take(&mut rt.check_requested) {
        rt.notice.check_now(waker(ctx));
    }
    rt.notice.tick(rt.notice.start_preference(), waker(ctx));
}

/// The notice, and the release page in the browser on Download
pub(crate) fn show(app: &mut MaterialCraftApp, ctx: &egui::Context) {
    if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
}

/// Draws `notice` in the bottom-right corner and returns the release page when Download was clicked
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the panels, in the bottom-right corner of the window
    let corner = ctx.content_rect().right_bottom() - egui::vec2(16.0, 40.0);
    egui::Area::new(egui::Id::unique("fortibyte_update_notice"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(corner)
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_max_width(360.0);
                match &shown {
                    Shown::Checking => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(fortibyte_update::CHECKING);
                        });
                    }
                    Shown::Available(update) => {
                        ui.label(egui::RichText::new(update.message()).strong());
                    }
                    Shown::Message(message) => {
                        ui.label(message.as_str());
                    }
                }
                ui.horizontal(|ui| {
                    if matches!(shown, Shown::Available(_)) && ui.button(fortibyte_update::DOWNLOAD).clicked() {
                        download = true;
                    }
                    if ui.button(fortibyte_update::DISMISS).clicked() {
                        dismiss = true;
                    }
                });
            });
        });
    if download {
        return notice.download();
    }
    if dismiss {
        notice.dismiss();
    }
    None
}

/// Opens the notice of a newer version for a test in another module
#[cfg(test)]
pub(crate) fn open_notice_for_test(app: &mut MaterialCraftApp) {
    tests::open_notice(app);
}

#[cfg(test)]
#[path = "updates_ui.test.rs"]
mod tests;
