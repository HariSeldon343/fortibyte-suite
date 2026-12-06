//! Help ▸ Check for updates and the check at start, through `fortibyte-update`: the Fortibyte
//! catalog, read at start at most once a day (unless Preferences says not to) and on request. A
//! newer version shows a notice in a corner of the window, which leaves the window working:
//! Download opens the release page in the browser, and nothing is downloaded or installed.

use crate::PdfCraftApp;

/// Pdfbyte in the Fortibyte catalog.
#[cfg(not(target_arch = "wasm32"))]
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "pdfcraft", name: "Pdfbyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Updates {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    #[cfg(not(target_arch = "wasm32"))]
    notice: fortibyte_update::Notice,
}

impl Default for Updates {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            notice: fortibyte_update::Notice::new(CATALOG_APP),
        }
    }
}

impl PdfCraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless Preferences says not to.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        let settings = self.updates.notice.settings().cloned().unwrap_or_else(fortibyte_update::Settings::from_env);
        self.updates.notice.enable(settings, on);
    }

    /// Reads the catalog with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_update_settings(&mut self, settings: fortibyte_update::Settings) {
        let at_start = self.updates.notice.checks_at_start();
        self.updates.notice.enable(settings, at_start);
    }

    /// What the update notice shows, if it is open.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates.notice.shown()
    }

    /// Help ▸ Check for updates: asks the catalog now and shows the answer in the notice.
    pub fn check_for_updates(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let wake = self.update_waker();
            self.updates.notice.check_now(wake);
        }
    }

    /// Starts the check at start on the first frame and picks up the answers (each frame).
    pub(crate) fn poll_updates(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let wake = self.update_waker();
            let allowed = self.update_check_at_start;
            self.updates.notice.tick(allowed, wake);
        }
    }

    /// Repaints when a check's thread has its answer.
    #[cfg(not(target_arch = "wasm32"))]
    fn update_waker(&self) -> impl FnOnce() + Send + 'static {
        let ctx = self.ctx.clone();
        move || {
            if let Some(ctx) = ctx {
                ctx.request_repaint();
            }
        }
    }
}

/// The update notice, in the bottom-right corner. Not modal: the pages and the menus keep working.
pub(crate) fn dialog(app: &mut PdfCraftApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(url) = show_notice(&mut app.updates.notice, ctx) {
        app.open_url(&url);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

/// Draws `notice` and returns the release page when Download was clicked.
#[cfg(not(target_arch = "wasm32"))]
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the pages and panels, in the bottom-right corner of the window.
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
