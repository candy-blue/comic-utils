mod commands;
mod core;
mod error;
mod models;
mod services;

use std::sync::Arc;
use tauri::window::Color;
use tauri::{Manager, Theme, WebviewUrl, WebviewWindowBuilder};

use commands::{AppState, WindowEffect};
use models::WindowMaterial;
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

            let use_mica = initial_settings.window_material == WindowMaterial::Mica;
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
            .transparent(use_mica)
            .drag_and_drop(true);

            if let Some(theme) = win_theme {
                builder = builder.theme(Some(theme));
            }

            if !use_mica {
                let bg = match win_theme {
                    Some(Theme::Dark) => Some(Color(32, 32, 32, 255)),
                    Some(Theme::Light) => Some(Color(243, 243, 243, 255)),
                    _ => None,
                };
                if let Some(color) = bg {
                    builder = builder.background_color(color);
                }
            }

            let window = builder.build()?;
            let mut effect = "none";

            #[cfg(target_os = "windows")]
            if use_mica {
                if let Ok(hwnd) = window.hwnd() {
                    use windows_sys::Win32::Graphics::Dwm::{
                        DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DWM_BB_ENABLE,
                        DWM_BLURBEHIND,
                    };
                    use windows_sys::Win32::UI::Controls::MARGINS;

                    // Keep the normal redirection surface (avoiding WS_EX_NOREDIRECTIONBITMAP
                    // drag ghosting on decorated windows), but explicitly disable tao's legacy
                    // Vista/7 DwmEnableBlurBehindWindow before applying native Win11 Mica.
                    let bb = DWM_BLURBEHIND {
                        dwFlags: DWM_BB_ENABLE,
                        fEnable: 0,
                        hRgnBlur: std::ptr::null_mut(),
                        fTransitionOnMaximized: 0,
                    };
                    let margins = MARGINS {
                        cxLeftWidth: -1,
                        cxRightWidth: -1,
                        cyTopHeight: -1,
                        cyBottomHeight: -1,
                    };
                    unsafe {
                        let _ = DwmEnableBlurBehindWindow(hwnd.0 as _, &bb);
                        let _ = DwmExtendFrameIntoClientArea(hwnd.0 as _, &margins);
                    }
                }

                let dark_opt = match initial_settings.theme.as_str() {
                    "dark" => Some(true),
                    "light" => Some(false),
                    _ => None,
                };
                if window_vibrancy::apply_mica(&window, dark_opt).is_ok() {
                    effect = "mica";
                }
            }

            let _ = window.show();
            app.manage(WindowEffect(effect.to_string()));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_window_effect,
            commands::restart_app,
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
