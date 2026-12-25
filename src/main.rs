#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod config;
mod fmt;
mod fonts;
mod gfx;
mod hotkey;
mod ipc;
mod overlay;
mod recorder;
mod ring;
mod selftest;
mod service;
mod system;
mod tray;
mod trim;
mod ui;
mod winutil;

use config as C;
use serde_json::json;
use std::io::Write;
use std::path::PathBuf;

// no console in a windowed program, so panics go to a log file
fn install_panic_log() {
    std::panic::set_hook(Box::new(|info| {
        let _ = std::fs::create_dir_all(C::data_dir());
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(C::app_log()) {
            let _ = writeln!(f, "{} {info}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
        }
    }));
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| argv.iter().any(|a| a == f);
    let value = |f: &str| argv.iter().position(|a| a == f).and_then(|i| argv.get(i + 1)).cloned();
    if has("--version") || has("-v") {
        winutil::attach_parent_console();
        println!("{}", C::VERSION);
        return;
    }
    if has("--help") || has("-h") {
        winutil::attach_parent_console();
        println!("usage: DrzReplayWIN [command]\n\n  (no command)  open the window\n  save          save a replay now\n  record        start or stop recording a full video\n  restart       restart the recorder\n  quit          stop the recorder\n  --version, -v");
        return;
    }
    if let Some(dir) = value("--selftest") {
        install_panic_log();
        winutil::attach_parent_console();
        std::process::exit(selftest::run(&PathBuf::from(dir)));
    }
    install_panic_log();
    winutil::set_dpi_aware();
    if has("--window") {
        std::process::exit(ui::run_window(None));
    }
    // a mistyped option must not start the recorder either
    if let Some(f) = argv.iter().find(|a| a.starts_with('-') && !matches!(a.as_str(), "--background" | "--updated" | "--after")) {
        winutil::attach_parent_console();
        eprintln!("{}: unknown option: {f} (try --help)", C::APP_NAME);
        std::process::exit(2);
    }
    if let Some(pid) = value("--after").and_then(|p| p.parse().ok()) {
        winutil::wait_for_exit(pid, 20);
    }
    let cmd = argv.iter().find(|a| !a.starts_with('-')).cloned().unwrap_or_else(|| "show".into());
    let quiet = has("--background") || has("--updated");
    // a typo must not start the recorder
    if !quiet && !matches!(cmd.as_str(), "show" | "save" | "record" | "quit" | "restart") {
        winutil::attach_parent_console();
        eprintln!("{}: unknown command: {cmd} (try --help)", C::APP_NAME);
        std::process::exit(2);
    }
    if let Some(a) = argv.iter().filter(|a| !a.starts_with('-')).nth(1).filter(|_| !quiet) {
        winutil::attach_parent_console();
        eprintln!("{}: unknown argument: {a} (try --help)", C::APP_NAME);
        std::process::exit(2);
    }
    if let Some(reply) = ipc::request(if quiet { "ping" } else { &cmd }, json!({})) {
        winutil::attach_parent_console();
        if reply.get("ok").and_then(|o| o.as_bool()).unwrap_or(true) {
            std::process::exit(0);
        }
        eprintln!("{}: {cmd} failed", C::APP_NAME);
        std::process::exit(1);
    }
    if matches!(cmd.as_str(), "save" | "record" | "quit") {
        winutil::attach_parent_console();
        eprintln!("{} is not running", C::APP_NAME);
        std::process::exit(1);
    }
    let (svc, rx) = service::Service::start(!quiet && cmd != "restart", has("--updated"), false);
    std::process::exit(svc.run(rx));
}
