//! SwiftClean desktop application library.

mod bridge;
mod commands;
mod logging;

use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub helper: Mutex<bridge::HelperManager>,
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState { helper: Mutex::new(bridge::HelperManager::default()) })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::detect_language,
            commands::load_settings,
            commands::save_settings,
            commands::set_backdrop,
            commands::log_ui,
            commands::open_external,
            commands::reveal_path,
            commands::helper_status,
            commands::helper_start,
            commands::helper_stop,
            commands::priv_op,
            commands::system_overview,
            commands::power_overview,
            commands::cleaner_scan,
            commands::disk_scan,
            commands::startup_scan,
            commands::uninstall_list,
            commands::updater_check,
            commands::updater_download,
            commands::updater_install,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            bridge::prepare_startup(&handle);
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    let _ = window_vibrancy::apply_mica(&window, Some(true));
                }
                let _ = window.show();
                let _ = window.set_focus();
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build SwiftClean")
        .run(|app_handle, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                bridge::shutdown(app_handle);
            }
        });
}
