pub mod android;
pub mod commands;
pub mod core;
pub mod emulator;
pub mod flutter;
pub mod hardware;
pub mod platform;
pub mod virtualization;

use std::sync::Arc;

use tauri::{Emitter, Manager, RunEvent};

use crate::emulator::session::{DeviceStatus, SessionManager};

pub fn run() {
    tracing_subscriber::fmt::init();

    let app = tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            let sessions = SessionManager::new(Arc::new(move |status: DeviceStatus| {
                if let Err(e) = handle.emit("device-status", status) {
                    tracing::warn!("failed to emit device status: {e}");
                }
            }));
            app.manage(commands::AppState::load(sessions));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_environment,
            commands::get_settings,
            commands::save_settings,
            commands::get_host_info,
            commands::list_images,
            commands::list_devices,
            commands::save_device,
            commands::clone_device,
            commands::delete_device,
            commands::start_device,
            commands::stop_device,
            commands::read_logcat,
            commands::install_apk,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build ArhzDroid");

    app.run(|handle, event| {
        // Shut guests down cleanly before the app goes away.
        if let RunEvent::ExitRequested { api, .. } = event {
            let sessions = handle.state::<commands::AppState>().sessions.clone();
            if sessions.has_active() {
                api.prevent_exit();
                let handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    sessions.stop_all().await;
                    handle.exit(0);
                });
            }
        }
    });
}
