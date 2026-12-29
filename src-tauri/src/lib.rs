mod commands;
mod core;
mod error;
mod models;
mod services;

use std::sync::Arc;
use tauri::window::Color;
use tauri::{Manager, Theme, WebviewUrl, WebviewWindowBuilder};

use commands::AppState;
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

            let win_theme = match initial_settings.theme.as_str() {
                "light" => Some(Theme::Light),
                "dark" => Some(Theme::Dark),
                _ => None,
            };
            let title = if initial_settings.language == "en" {
                "Comic Utils"
            } else {
                "Comic Utils - 漫画工具箱"
            };

            let mut builder = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App("index.html".into()),
            )
            .title(title)
            .inner_size(1200.0, 760.0)
            .min_inner_size(960.0, 640.0)
            .center()
            .visible(false)
            .transparent(false)
            .drag_and_drop(true);

            if let Some(theme) = win_theme {
                builder = builder.theme(Some(theme));
            }

            let bg = match win_theme {
                Some(Theme::Dark) => Some(Color(32, 32, 32, 255)),
                Some(Theme::Light) => Some(Color(243, 243, 243, 255)),
                _ => None,
            };
            if let Some(color) = bg {
                builder = builder.background_color(color);
            }

            let window = builder.build()?;
            let _ = window.show();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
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
