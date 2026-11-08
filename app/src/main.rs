//! Casual Enjoyer: the desktop shell around the core and the page.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(test)]
mod installer;
mod ipc;
mod run_mode;
mod runtime;
mod updates;

use std::sync::{Arc, Mutex, PoisonError};

use casual_adapters::app_log::AppLog;
use casual_adapters::{data_dir, data_move};
use casual_core::app::Input;
use tauri::webview::PageLoadEvent;
use tauri::{Emitter, Manager, RunEvent, WebviewWindowBuilder, WindowEvent};
use tokio::sync::{mpsc, oneshot};

use crate::ipc::Bridge;
use crate::runtime::Event;

/// The page's own origins: the built page, and the dev server under `tauri dev`. Nothing
/// else may load in the window (07 C8); links leave through the allow-list (07 C6).
fn own_page(url: &tauri::Url) -> bool {
    matches!(
        (url.scheme(), url.host_str()),
        ("tauri", _) | ("http" | "https", Some("tauri.localhost"))
    ) || (cfg!(debug_assertions)
        && url.scheme() == "http"
        && url.host_str() == Some("localhost")
        && url.port() == Some(5173))
}

fn main() {
    let (events, inbox) = mpsc::unbounded_channel::<Event>();
    let quit_events = events.clone();
    let context = tauri::generate_context!();
    // The updater runs only with its public key in the config (07 U1): until the owner has
    // made the signing key, updates are off.
    let updatable = updates::configured(context.config());
    let mut builder = tauri::Builder::default();
    if updatable {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }
    builder
        // W10 (07; owner's decision of 2026-11-07): one instance. A second start brings the
        // running window forward and quits.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            ipc::snapshot,
            ipc::send,
            ipc::open_link,
            ipc::app_version,
            ipc::report_error,
        ])
        .setup(move |app| {
            let dirs = data_dir::resolve(
                std::env::var_os(data_dir::OVERRIDE_VAR),
                app.path().local_data_dir().ok(),
                app.path().data_dir().ok(),
            )?;
            std::fs::create_dir_all(&dirs.app)?;
            // 0.9's folder comes over before anything opens a file in the data folder,
            // the app's log included (07 P13)
            let moved = dirs
                .legacy
                .as_deref()
                .map(|legacy| data_move::bring_over(legacy, &dirs.app));
            if AppLog::new(&dirs.app).install().is_err() {
                eprintln!("the app log could not be installed");
            }
            log::info!("the app starts, version {}", env!("CARGO_PKG_VERSION"));
            if let Some(outcome) = &moved {
                data_move::log(outcome);
            }
            let hidden = run_mode::hidden(std::env::var_os(run_mode::HIDDEN_VAR));

            let latest = Arc::new(Mutex::new(None));
            app.manage(Bridge {
                events: events.clone(),
                snapshot: Arc::clone(&latest),
                check_run: hidden,
            });
            let handle = app.handle().clone();
            let show: runtime::Show = Box::new(move |snapshot| {
                let Ok(json) = serde_json::to_value(snapshot) else {
                    return;
                };
                *latest.lock().unwrap_or_else(PoisonError::into_inner) = Some(json.clone());
                let _ = handle.emit_to("main", "snapshot", json);
            });
            tauri::async_runtime::spawn(runtime::run(
                dirs.app.clone(),
                events.clone(),
                inbox,
                show,
                hidden,
                (updatable && !hidden).then(|| updates::Updates::new(app.handle().clone())),
            ));

            build_window(app, dirs.webview, hidden, events.clone())?;
            Ok(())
        })
        .build(context)
        .expect("Tauri could not start the app")
        .run(move |_app, event| {
            if let RunEvent::ExitRequested { .. } = event {
                // The journal and the day's requests are written before the app goes
                // (03 §16, "Journal losses").
                let (done, finished) = oneshot::channel();
                if quit_events.send(Event::Quit(done)).is_ok() {
                    let _ = tauri::async_runtime::block_on(finished);
                }
            }
        });
}

/// Builds the main window: declared in tauri.conf.json and built here, so that its webview
/// keeps its data in the app's own folder, or in a check run's (07 P13). It shows once its
/// page has loaded (07 W2), and its minimize, restore and focus go to the loop (02 AR-7,
/// 04 §6.2).
fn build_window(
    app: &tauri::App,
    webview_dir: std::path::PathBuf,
    hidden: bool,
    events: mpsc::UnboundedSender<Event>,
) -> Result<(), Box<dyn std::error::Error>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .cloned()
        .ok_or("tauri.conf.json declares no main window")?;
    let window = WebviewWindowBuilder::from_config(app.handle(), &config)?
        .data_directory(webview_dir)
        .on_navigation(own_page)
        .on_page_load(move |window, payload| {
            // W2 (docs/spec/07): the window shows only once its page has loaded,
            // so the user never sees it empty. A failed show leaves it hidden.
            if matches!(payload.event(), PageLoadEvent::Finished) {
                log::info!("the page has loaded");
                if !hidden {
                    let _ = window.show();
                }
            }
        })
        .build()?;
    let window_events = events;
    let watched = window.clone();
    let minimized = Arc::new(Mutex::new(false));
    window.on_window_event(move |event| {
        let input = match event {
            // 02 AR-7: minimize and restore come from the window system.
            WindowEvent::Resized(_) => {
                let now = watched.is_minimized().unwrap_or(false);
                let mut was = minimized.lock().unwrap_or_else(PoisonError::into_inner);
                if *was == now {
                    return;
                }
                *was = now;
                Input::Minimized(now)
            }
            WindowEvent::Focused(focused) => Input::Focused(*focused),
            _ => return,
        };
        let _ = window_events.send(Event::Input(Box::new(input)));
    });
    Ok(())
}
