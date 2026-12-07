use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use fortibyte_update::testing::{CatalogServer, Reply, TempConfig, catalog, release_url};

use super::*;
use crate::menus;
use crate::state::UiState;
use materialcraft_engine::sample_session;

const COMMAND: &str = "ui.help.checkForUpdates";
const AT_START: &str = "ui.help.checkForUpdatesAtStart";

fn app() -> MaterialCraftApp {
    MaterialCraftApp::headless(sample_session(), UiState::default())
}

fn newer() -> String {
    catalog("materialcraft", "Materiabyte", "99.0.0", &release_url("materiabyte-v99.0.0"))
}

/// The notice of a newer version, from a catalog on 127.0.0.1 that answers once
pub(super) fn open_notice(app: &mut MaterialCraftApp) {
    let config = TempConfig::new("materiabyte-open-notice");
    let server = CatalogServer::start(newer());
    app.set_update_settings(config.settings(&server));
    app.updates_rt.notice.check_now(|| {});
    let deadline = Instant::now() + Duration::from_secs(30);
    while !matches!(app.update_notice(), Some(fortibyte_update::Shown::Available(_))) {
        app.updates_rt.notice.tick(false, || {});
        assert!(Instant::now() < deadline, "the catalog did not answer");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The whole window, reading the catalog from `server` and keeping its files in `config`;
/// `at_start`: the desktop app's check at start
fn harness(config: &TempConfig, server: &CatalogServer, at_start: bool) -> Harness<'static, MaterialCraftApp> {
    let mut app = app();
    app.set_update_settings(config.settings(server));
    app.set_startup_update_check(at_start);
    let mut h = Harness::builder().with_size(egui::vec2(1600.0, 960.0)).build_ui_state(
        |ui, app: &mut MaterialCraftApp| {
            app.step(ui.ctx());
            app.draw(ui);
        },
        app,
    );
    h.run_steps(2);
    h
}

/// Runs frames until a label contains `text`, then a few more: a new notice is laid out on its
/// first frame and drawn in its place from the next
fn wait_for(h: &mut Harness<'static, MaterialCraftApp>, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while h.query_by_label_contains(text).is_none() {
        h.step();
        assert!(Instant::now() < deadline, "timed out waiting for {text:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
    h.run_steps(3);
}

fn run_for(h: &mut Harness<'static, MaterialCraftApp>, time: Duration) {
    let deadline = Instant::now() + time;
    while Instant::now() < deadline {
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The link the frames after a click asked the browser to open
fn opened_url(h: &mut Harness<'static, MaterialCraftApp>) -> Option<String> {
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

fn menu(h: &mut Harness<'static, MaterialCraftApp>, id: &str) {
    let ctx = h.ctx.clone();
    menus::invoke(h.state_mut(), &ctx, id);
    h.run_steps(2);
}

#[test]
fn the_update_app_names_this_repository() {
    assert_eq!(crate::UPDATE_APP.id, "materialcraft");
    assert_eq!(crate::UPDATE_APP.name, "Materiabyte");
    assert_eq!(crate::UPDATE_APP.repo, "storytold/materialcraft");
    assert_eq!(crate::UPDATE_APP.bundle_id(), "it.fortibyte.materiabyte");
    assert!(crate::UPDATE_APP.icon_png.is_some());
}

#[test]
fn the_command_is_in_the_help_menu() {
    let item = menus::CATALOG.iter().find(|item| item.id == COMMAND).unwrap();
    assert_eq!(item.menu, "Help");
    assert_eq!(item.label, "Check for updates...");
    assert!(menus::implemented(COMMAND));
    assert!(menus::enabled(&app(), COMMAND));
    let item = menus::CATALOG.iter().find(|item| item.id == AT_START).unwrap();
    assert_eq!(item.menu, "Help");
    assert_eq!(item.label, "Check for updates when Materiabyte starts");
    assert!(menus::enabled(&app(), AT_START));
}

#[test]
fn a_new_app_is_idle_and_does_not_check_at_start() {
    let rt = Runtime::default();
    assert!(!rt.check_requested);
    assert!(!rt.notice.enabled(), "off, and off the network, until the desktop app turns it on");
    assert!(rt.notice.shown().is_none());
}

#[test]
fn the_check_at_start_shows_the_notice_and_download_opens_the_release_page() {
    let config = TempConfig::new("materiabyte-start");
    let server = CatalogServer::start(newer());
    let mut h = harness(&config, &server, true);
    wait_for(&mut h, "Materiabyte 99.0.0 is available");
    assert_eq!(server.connections(), 1);
    h.get_by_label("Download").click();
    assert_eq!(opened_url(&mut h).as_deref(), Some(release_url("materiabyte-v99.0.0").as_str()));
    h.run_steps(2);
    assert!(h.query_by_label_contains("is available").is_none(), "Download closes the notice");
}

#[test]
fn the_check_at_start_runs_only_when_turned_on() {
    for on in [false, true] {
        let config = TempConfig::new(if on { "materiabyte-start-on" } else { "materiabyte-start-off" });
        let server = CatalogServer::start(newer());
        let mut h = harness(&config, &server, on);
        run_for(&mut h, Duration::from_millis(800));
        assert_eq!(server.connections(), usize::from(on), "check at start {on}");
    }
}

#[test]
fn the_menu_command_starts_a_check_on_the_next_frame() {
    let config = TempConfig::new("materiabyte-menu");
    let server = CatalogServer::start(catalog("materialcraft", "Materiabyte", materialcraft_engine::VERSION, &release_url("x")));
    let mut app = app();
    app.set_update_settings(config.settings(&server));
    let ctx = egui::Context::default();
    menus::invoke(&mut app, &ctx, COMMAND);
    assert!(app.updates_rt.check_requested);
    assert!(app.update_notice().is_none(), "the check waits for the frame");
    tick(&mut app, &ctx);
    assert!(!app.updates_rt.check_requested);
    assert_eq!(app.update_notice(), Some(&fortibyte_update::Shown::Checking));
    drop(app);

    let mut h = harness(&config, &server, false);
    menu(&mut h, COMMAND);
    wait_for(&mut h, "is the newest version");
    let failing = CatalogServer::reply(Reply::Raw(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec()));
    h.state_mut().set_update_settings(config.settings(&failing));
    menu(&mut h, COMMAND);
    wait_for(&mut h, "Could not check for updates");
}

#[test]
fn a_requested_check_shows_its_progress() {
    let config = TempConfig::new("materiabyte-progress");
    // A catalog that never answers: the check stays running
    let silent = CatalogServer::reply(Reply::Silence);
    let mut h = harness(&config, &silent, false);
    menu(&mut h, COMMAND);
    wait_for(&mut h, "Checking for updates");
    h.get_by_label("Dismiss").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("Checking for updates").is_none(), "Dismiss closes the notice");
}

#[test]
fn with_the_switch_off_nothing_reaches_the_network() {
    let config = TempConfig::new("materiabyte-off");
    config.turn_off();
    let server = CatalogServer::start(newer());
    let mut h = harness(&config, &server, true);
    run_for(&mut h, Duration::from_millis(800));
    assert!(h.query_by_label_contains("is available").is_none());
    menu(&mut h, COMMAND);
    wait_for(&mut h, "Checking for updates is turned off");
    assert_eq!(server.connections(), 0, "no request with update-check.json off");
}

/// Unticking Help > "Check for updates when Materiabyte starts" keeps the next start off the
/// network; Help > Check for updates still asks
#[test]
fn the_start_box_keeps_the_next_start_off_the_network() {
    let config = TempConfig::new("materiabyte-pref");
    let server = CatalogServer::start(newer());
    let mut h = harness(&config, &server, true);
    assert!(h.state().checks_updates_at_start(), "on by default");
    wait_for(&mut h, "Materiabyte 99.0.0 is available");
    menu(&mut h, AT_START);
    assert!(!h.state().checks_updates_at_start());
    assert!(!fortibyte_update::at_start_on(config.path(), "materialcraft"), "kept in the configuration folder");
    // A day later: without this the 24 hours since the first start would keep the next one
    // quiet whatever the preference says
    std::fs::remove_file(config.path().join(fortibyte_update::FOLDER).join(fortibyte_update::STATE_FILE)).unwrap();
    drop(h);

    // The next start reads the preference and asks nothing
    let mut h = harness(&config, &server, true);
    assert!(!h.state().checks_updates_at_start());
    run_for(&mut h, Duration::from_millis(800));
    assert_eq!(server.connections(), 1, "nothing is asked at the next start");
    assert!(h.query_by_label_contains("is available").is_none());
    menu(&mut h, COMMAND);
    wait_for(&mut h, "Materiabyte 99.0.0 is available");
    assert_eq!(server.connections(), 2, "a check on request still asks");
}

/// Ctrl+Shift+E opens the export window when nothing holds the keyboard
fn press_export(app: &mut MaterialCraftApp) {
    let ctx = egui::Context::default();
    let modifiers = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
    let input = egui::RawInput {
        events: vec![egui::Event::Key { key: egui::Key::E, physical_key: None, pressed: true, repeat: false, modifiers }],
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| menus::shortcuts(app, ui.ctx()));
    output.textures_delta.clear();
}

#[test]
fn shortcuts_work_with_the_notice_open() {
    let mut app = app();
    open_notice(&mut app);
    assert!(!blocks_input(&app));
    press_export(&mut app);
    assert!(app.ui.windows.export, "the notice is not modal");
    assert!(app.update_notice().is_some(), "the notice stays");
}
