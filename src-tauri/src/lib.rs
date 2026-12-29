mod commands;
mod core;
mod error;
mod models;
mod services;

use std::sync::Arc;
use tauri::{Manager, Theme};

use commands::{AppState, WindowEffect};
use services::config::ConfigService;
use services::task_manager::TaskManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let config = Arc::new(ConfigService::load());
            let initial_settings = config.get();
            let tasks = TaskManager::new(app.handle().clone(), config.clone());

            app.manage(AppState { config, tasks });

            let mut effect = "none";

            if let Some(window) = app.get_webview_window("main") {
                match initial_settings.theme.as_str() {
                    "light" => {
                        let _ = window.set_theme(Some(Theme::Light));
                    }
                    "dark" => {
                        let _ = window.set_theme(Some(Theme::Dark));
                    }
                    _ => {
                        let _ = window.set_theme(None);
                    }
                }

                let title = if initial_settings.language == "en" {
                    "Comic Utils"
                } else {
                    "Comic Utils - 漫画工具箱"
                };
                let _ = window.set_title(title);

                #[cfg(target_os = "windows")]
                {
                    if window_vibrancy::apply_mica(&window, None).is_ok() {
                        effect = "mica";
                    } else if window_vibrancy::apply_acrylic(&window, None).is_ok() {
                        effect = "acrylic";
                    }
                }
            }

            app.manage(WindowEffect(effect.to_string()));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_window_effect,
            commands::filter_paths,
            commands::inspect_paths,
            commands::enqueue_pack,
            commands::enqueue_convert,
            commands::enqueue_extract,
            commands::list_tasks,
            commands::pause_task,
            commands::resume_task,
            commands::retry_task,
            commands::retry_failed_tasks,
            commands::cancel_task,
            commands::delete_task,
            commands::pause_all,
            commands::resume_all,
            commands::clear_finished_tasks,
            commands::clear_all_tasks,
            commands::get_settings,
            commands::update_settings,
            commands::check_for_updates,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Comic Utils");
}
