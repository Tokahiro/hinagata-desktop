// Without this, Windows also opens a console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use log::LevelFilter;
use tauri::{App, AppHandle, Builder, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

fn main() -> ExitCode {
    // This plugin must be the first one, so that a second instance exits immediately.
    let single_instance = tauri_plugin_single_instance::init(|app, _, _| show_window(app));
    let builder = Builder::default()
        .plugin(single_instance)
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(error) = start(app) {
                fail_to_start(app, error.as_ref());
            }
            Ok(())
        });
    match desktop::with_commands(builder).run(desktop::context()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn start(app: &App) -> Result<(), Box<dyn Error>> {
    // Otherwise the log plugin creates the log folder, readable for other users. On Linux, it is in
    // the data folder.
    app::create_folder(&app.path().app_log_dir()?)?;
    // Added here and not in `main`, because there a log folder that is not writable ends the
    // program without a message.
    let log = tauri_plugin_log::Builder::new().level(LevelFilter::Warn);
    app.handle().plugin(log.build())?;
    let data = env::var_os("EXPENSES_DATA_DIR").filter(|folder| !folder.is_empty());
    desktop::start(app, data.map(PathBuf::from))
}

/// Shows the error in a dialog, because a program started from a menu has no visible output.
fn fail_to_start(app: &App, error: &dyn Error) {
    log::error!("failed to start: {error}");
    let handle = app.handle().clone();
    app.dialog()
        .message(error.to_string())
        .title("Expenses does not start")
        .kind(MessageDialogKind::Error)
        .show(move |_| handle.exit(1));
}

fn show_window(app: &AppHandle) {
    let shown = app.webview_windows().into_values().try_for_each(|window| {
        window.unminimize()?;
        window.set_focus()
    });
    if let Err(error) = shown {
        log::warn!("cannot focus the window: {error}");
    }
}
