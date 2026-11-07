//! Casual Enjoyer: the desktop shell around the core and the page.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod run_mode;

use casual_adapters::data_dir;
use tauri::webview::PageLoadEvent;
use tauri::{Manager, WebviewWindowBuilder};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dirs = data_dir::resolve(
                std::env::var_os(data_dir::OVERRIDE_VAR),
                app.path().data_dir().ok(),
            )?;
            let hidden = run_mode::hidden(std::env::var_os(run_mode::HIDDEN_VAR));

            // The window is declared in tauri.conf.json and built here, so that a check
            // run can give the webview a data folder of its own.
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .cloned()
                .ok_or("tauri.conf.json declares no main window")?;
            let mut window = WebviewWindowBuilder::from_config(app.handle(), &config)?;
            if let Some(dir) = dirs.webview {
                window = window.data_directory(dir);
            }
            window
                .on_page_load(move |window, payload| {
                    // W2 (docs/spec/07): the window shows only once its page has loaded,
                    // so the user never sees it empty. A failed show leaves it hidden.
                    if matches!(payload.event(), PageLoadEvent::Finished) && !hidden {
                        let _ = window.show();
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Tauri could not start the app");
}
