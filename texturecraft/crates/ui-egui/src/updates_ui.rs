//! Software updates on the desktop, through `fortibyte-update`: the check at start (at most once a
//! day, and only while Help > "Check for updates when Texturebyte starts" is ticked), Help > Check
//! for Updates, and a notice in a corner of the window with Download, which opens the release page
//! in the browser. Nothing is downloaded or installed: craft-update's installer stays off in this
//! edition, and the notice leaves the window working.

use crate::TextureCraftApp;

/// Texturebyte in the Fortibyte catalog.
pub const CATALOG_APP: fortibyte_update::App = fortibyte_update::App { id: "texturecraft", name: "Texturebyte", version: env!("CARGO_PKG_VERSION") };

pub(crate) struct Runtime {
    /// Off, and off the network, until the desktop app turns it on, so tests never reach it.
    notice: fortibyte_update::Notice,
    check_requested: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self { notice: fortibyte_update::Notice::new(CATALOG_APP), check_requested: false }
    }
}

impl TextureCraftApp {
    /// Turns the checks on with this process's environment, as the desktop app does; `on`: the
    /// first frame starts the check at start, unless the preference says not to.
    pub fn set_startup_update_check(&mut self, on: bool) {
        let settings = self.updates_rt.notice.settings().cloned().unwrap_or_else(fortibyte_update::Settings::from_env);
        self.updates_rt.notice.enable(settings, on);
    }

    /// Reads the catalog with `settings` (tests: a catalog on 127.0.0.1 and a temporary folder).
    pub fn set_update_settings(&mut self, settings: fortibyte_update::Settings) {
        let at_start = self.updates_rt.notice.checks_at_start();
        self.updates_rt.notice.enable(settings, at_start);
    }

    /// What the update notice shows, if it is open.
    pub fn update_notice(&self) -> Option<&fortibyte_update::Shown> {
        self.updates_rt.notice.shown()
    }

    /// Help > "Check for updates when Texturebyte starts": the preference, on by default.
    pub fn checks_updates_at_start(&self) -> bool {
        self.updates_rt.notice.start_preference()
    }

    /// Turns the check at start on or off from the next start; kept in the configuration folder
    /// (`Fortibyte/update-check-apps.json`).
    pub fn set_checks_updates_at_start(&mut self, on: bool) {
        let _ = self.updates_rt.notice.set_start_preference(on);
    }
}

/// Help > Check for Updates: the next frame asks the catalog; the notice shows the answer.
pub(crate) fn request_check(app: &mut TextureCraftApp, ctx: &egui::Context) {
    app.updates_rt.check_requested = true;
    ctx.request_repaint();
}

/// The notice is not modal: keys keep reaching the project behind it.
pub(crate) fn blocks_input(_app: &TextureCraftApp) -> bool {
    false
}

/// Repaints when a check's thread has its answer.
fn waker(ctx: &egui::Context) -> impl FnOnce() + Send + 'static {
    let ctx = ctx.clone();
    move || ctx.request_repaint()
}

/// Each frame: a requested check, the check at start on the first frame, and the answers.
pub(crate) fn tick(app: &mut TextureCraftApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    if std::mem::take(&mut rt.check_requested) {
        rt.notice.check_now(waker(ctx));
    }
    rt.notice.tick(rt.notice.start_preference(), waker(ctx));
}

/// The notice, and the release page in the browser on Download.
pub(crate) fn show(app: &mut TextureCraftApp, ctx: &egui::Context) {
    if let Some(url) = show_notice(&mut app.updates_rt.notice, ctx) {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
}

/// Draws `notice` in the bottom-right corner and returns the release page when Download was clicked.
fn show_notice(notice: &mut fortibyte_update::Notice, ctx: &egui::Context) -> Option<String> {
    use fortibyte_update::Shown;
    let shown = notice.shown()?.clone();
    let (mut download, mut dismiss) = (false, false);
    // Above the panels, in the bottom-right corner of the window.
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use craft_update::{Arch, Asset, Os, PackageKind, Platform, Release, pick_asset};
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};

    use super::*;
    use crate::state::Mode;

    /// The harness draws the UI, and the i18n tests switch the process-wide language to ones
    /// its fonts cannot draw.
    fn language() -> std::sync::MutexGuard<'static, ()> {
        crate::i18n::TEST_LANGUAGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn newer() -> String {
        catalog("texturecraft", "Texturebyte", "99.0.0", &release_url("texturebyte-v99.0.0"))
    }

    /// The app reading the catalog from `server` and keeping its files in `config`; `at_start`:
    /// the desktop app's check at start.
    fn harness(config: &TempConfig, server: &CatalogServer, at_start: bool) -> Harness<'static, TextureCraftApp> {
        let settings = config.settings(server);
        let session = texturecraft_engine::sample_session(256, 64).unwrap();
        let mut h = Harness::builder().with_size(egui::vec2(1600.0, 960.0)).build_eframe(|cc| {
            let mut app = TextureCraftApp::new(cc, session);
            app.set_update_settings(settings);
            app.set_startup_update_check(at_start);
            app.ui.windows.start = false;
            app
        });
        h.run_steps(2);
        h
    }

    /// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
    /// first frame and drawn in its place from the next.
    fn wait_for(h: &mut Harness<'static, TextureCraftApp>, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while h.query_by_label_contains(text).is_none() {
            h.step();
            assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
        h.run_steps(3);
    }

    fn run_for(h: &mut Harness<'static, TextureCraftApp>, time: Duration) {
        let deadline = Instant::now() + time;
        while Instant::now() < deadline {
            h.step();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The link the frames after a click asked the browser to open.
    fn opened_url(h: &mut Harness<'static, TextureCraftApp>) -> Option<String> {
        for _ in 0..6 {
            h.step();
            for command in &h.output().platform_output.commands {
                if let egui::OutputCommand::OpenUrl(open) = command {
                    return Some(open.url.clone());
                }
            }
        }
        None
    }

    fn menu(h: &mut Harness<'static, TextureCraftApp>, id: &str) {
        let ctx = h.ctx.clone();
        crate::menus::invoke(h.state_mut(), &ctx, id);
        h.run_steps(2);
    }

    #[test]
    fn default_runtime_is_idle() {
        let rt = Runtime::default();
        assert!(!rt.check_requested);
        assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
        assert!(rt.notice.shown().is_none());
    }

    #[test]
    fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
        let _language = language();
        let config = TempConfig::new("texturebyte-start");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        wait_for(&mut h, "Texturebyte 99.0.0 is available");
        assert_eq!(server.connections(), 1);
        // FORTIBYTE_NOTICE_PNG=<file>: the window with the notice, as a picture.
        if let Some(path) = std::env::var_os("FORTIBYTE_NOTICE_PNG") {
            h.render().expect("the window renders").save(path).expect("the picture is written");
        }
        h.get_by_label("Download").click();
        assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("texturebyte-v99.0.0").as_str()));
        h.run_steps(2);
        assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
    }

    #[test]
    fn the_check_at_start_runs_only_when_the_desktop_app_turns_it_on() {
        let _language = language();
        for on in [false, true] {
            let config = TempConfig::new(if on { "texturebyte-start-on" } else { "texturebyte-start-off" });
            let server = CatalogServer::start(newer());
            let mut h = harness(&config, &server, on);
            run_for(&mut h, Duration::from_millis(800));
            assert_eq!(server.connections(), usize::from(on), "check at start {on}");
        }
    }

    #[test]
    fn the_menu_item_runs_a_check_that_reports_its_outcome() {
        let _language = language();
        let config = TempConfig::new("texturebyte-menu");
        let server = CatalogServer::start(catalog("texturecraft", "Texturebyte", env!("CARGO_PKG_VERSION"), &release_url("x")));
        let mut h = harness(&config, &server, false);
        menu(&mut h, "ui.help.checkForUpdates");
        wait_for(&mut h, "is the newest version");
        assert_eq!(server.connections(), 1, "the check asked the catalog");

        let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
        h.state_mut().set_update_settings(config.settings(&failing));
        menu(&mut h, "ui.help.checkForUpdates");
        wait_for(&mut h, "Could not check for updates");
    }

    #[test]
    fn with_the_switch_off_nothing_reaches_the_network() {
        let _language = language();
        let config = TempConfig::new("texturebyte-off");
        config.turn_off();
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        run_for(&mut h, Duration::from_millis(800));
        assert!(h.query_by_label_contains("is available").is_none());
        menu(&mut h, "ui.help.checkForUpdates");
        wait_for(&mut h, "Checking for updates is turned off");
        assert_eq!(server.connections(), 0, "no request with update-check.json off");
    }

    /// Unticking Help > "Check for updates when Texturebyte starts" keeps the next start off the
    /// network; Help > Check for Updates still asks.
    #[test]
    fn the_start_box_keeps_the_next_start_off_the_network() {
        let _language = language();
        let config = TempConfig::new("texturebyte-pref");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        assert!(h.state().checks_updates_at_start(), "on by default");
        wait_for(&mut h, "Texturebyte 99.0.0 is available");
        menu(&mut h, "ui.help.checkForUpdatesAtStart");
        assert!(!h.state().checks_updates_at_start());
        assert!(!fortibyte_update::at_start_on(config.path(), "texturecraft"), "kept in the configuration folder");
        // A day later: without this the 24 hours since the first start would keep the next one
        // quiet whatever the preference says.
        std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
        drop(h);

        // The next start reads the preference and asks nothing.
        let mut h = harness(&config, &server, true);
        assert!(!h.state().checks_updates_at_start());
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), 1, "nothing is asked at the next start");
        assert!(h.query_by_label_contains("is available").is_none());
        menu(&mut h, "ui.help.checkForUpdates");
        wait_for(&mut h, "Texturebyte 99.0.0 is available");
        assert_eq!(server.connections(), 2, "a check on request still asks");
    }

    /// The notice is not modal: a key reaches the project with the notice open.
    #[test]
    fn keys_reach_the_project_with_the_notice_open() {
        let _language = language();
        let config = TempConfig::new("texturebyte-keys");
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, true);
        wait_for(&mut h, "Texturebyte 99.0.0 is available");
        assert_eq!(h.state().ui.mode, Mode::Painting);
        assert!(!crate::docking::input_blocked(h.state(), &h.ctx), "floating panels keep taking input");
        h.key_press(egui::Key::F8);
        h.step();
        assert_eq!(h.state().ui.mode, Mode::Baking, "the key works with the notice open");
        assert!(h.query_by_label_contains("is available").is_some(), "the notice stays");
    }

    #[test]
    fn the_update_app_finds_the_assets_a_release_publishes() {
        let names = [
            "texturecraft-0.4.0-macos-universal.dmg",
            "texturecraft-0.4.0-windows-x64.msi",
            "texturecraft-0.4.0-windows-x64-portable.zip",
            "texturecraft-0.4.0-linux-x86_64.AppImage",
            "texturecraft-0.4.0-linux-x86_64.tar.gz",
            "texturecraft-cli-0.4.0-macos-universal.zip",
            "texturecraft-web-0.4.0.zip",
        ];
        let assets = names.iter().map(|name| Asset { name: (*name).into(), size: 1, url: String::new(), sha256: None }).collect();
        let release = Release { assets, ..Default::default() };
        let stems = [crate::UPDATE_APP.id];
        let picked = |os, arch, kind| pick_asset(&release, &stems, Platform { os, arch }, &[kind]).map(|(asset, _)| asset.name.clone());
        assert_eq!(picked(Os::MacOs, Arch::Arm64, PackageKind::Dmg).as_deref(), Some(names[0]));
        assert_eq!(picked(Os::Windows, Arch::X64, PackageKind::Msi).as_deref(), Some(names[1]));
        assert_eq!(picked(Os::Windows, Arch::X64, PackageKind::PortableZip).as_deref(), Some(names[2]));
        assert_eq!(picked(Os::Linux, Arch::X64, PackageKind::AppImage).as_deref(), Some(names[3]));
        assert_eq!(picked(Os::Linux, Arch::X64, PackageKind::TarGz).as_deref(), Some(names[4]));
        assert_eq!(crate::UPDATE_APP.bundle_id(), "it.fortibyte.texturebyte");
        assert_eq!(crate::UPDATE_APP.repo, "storytold/texturecraft");
    }
}
