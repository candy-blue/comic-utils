use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::State;

use crate::core::utils::{
    build_output_path, collect_pack_folders, folder_has_direct_images, is_archive_file,
    is_image_file,
};
use crate::error::{AppError, AppResult};
use crate::models::{
    AppSettings, ArchiveFormat, ExtractMode, PathMeta, TaskItem, TaskOperation, UpdateInfo,
};
use crate::services::config::ConfigService;
use crate::services::task_manager::TaskManager;
use crate::services::updater;

pub struct AppState {
    pub config: Arc<ConfigService>,
    pub tasks: TaskManager,
}

pub struct WindowEffect(pub String);

#[tauri::command]
pub fn get_window_effect(effect: State<'_, WindowEffect>) -> String {
    effect.0.clone()
}

#[tauri::command]
pub fn filter_paths(paths: Vec<String>, mode: String) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    let is_folder_mode = mode == "folder";

    for raw in paths {
        let p = Path::new(&raw);
        let valid = if is_folder_mode {
            p.is_dir()
        } else {
            p.is_file() && is_archive_file(&raw)
        };
        if valid && seen.insert(raw.clone()) {
            result.push(raw);
        }
    }

    result
}

#[tauri::command]
pub async fn inspect_paths(paths: Vec<String>, mode: String, recursive: bool) -> Vec<PathMeta> {
    tokio::task::spawn_blocking(move || {
        let is_folder_mode = mode == "folder";
        let mut results = Vec::with_capacity(paths.len());

        for raw in paths {
            let p = PathBuf::from(&raw);
            if is_folder_mode {
                if !p.is_dir() {
                    results.push(PathMeta {
                        path: raw,
                        size_bytes: 0,
                        image_count: 0,
                        archive_count: 0,
                    });
                    continue;
                }

                let target_folders = collect_pack_folders(&[p], recursive);
                let mut image_folders = 0usize;
                let mut image_count = 0usize;
                let mut size_bytes = 0u64;

                for folder in target_folders {
                    if !folder_has_direct_images(&folder) {
                        continue;
                    }
                    image_folders += 1;
                    if let Ok(entries) = fs::read_dir(&folder) {
                        for entry in entries.flatten() {
                            let ep = entry.path();
                            if ep.is_file() {
                                if let Some(name) = ep.file_name().and_then(|n| n.to_str()) {
                                    if is_image_file(name) {
                                        image_count += 1;
                                        size_bytes +=
                                            entry.metadata().map(|m| m.len()).unwrap_or(0);
                                    }
                                }
                            }
                        }
                    }
                }

                results.push(PathMeta {
                    path: raw,
                    size_bytes,
                    image_count,
                    archive_count: image_folders,
                });
            } else {
                let size_bytes = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                results.push(PathMeta {
                    path: raw,
                    size_bytes,
                    image_count: 0,
                    archive_count: 1,
                });
            }
        }

        results
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
pub fn enqueue_pack(
    state: State<'_, AppState>,
    paths: Vec<String>,
    format: String,
    recursive: bool,
    output_dir: Option<String>,
) -> AppResult<Vec<TaskItem>> {
    let fmt = ArchiveFormat::parse(&format)?;
    let out_dir = output_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let input_dirs: Vec<PathBuf> = paths
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .collect();

    if input_dirs.is_empty() {
        return Err(AppError::InvalidInput("No valid folders provided".to_string()));
    }

    let targets = collect_pack_folders(&input_dirs, recursive);
    let mut created = Vec::with_capacity(targets.len());

    for folder in targets {
        let output_path = build_output_path(&folder, out_dir.as_deref(), fmt.extension(), false);
        let item = state.tasks.enqueue_task(
            TaskOperation::Pack,
            folder.to_string_lossy().to_string(),
            Some(output_path.to_string_lossy().to_string()),
            Some(fmt.extension().to_string()),
            None,
        );
        created.push(item);
    }

    Ok(created)
}

#[tauri::command]
pub fn enqueue_convert(
    state: State<'_, AppState>,
    paths: Vec<String>,
    format: String,
    output_dir: Option<String>,
) -> AppResult<Vec<TaskItem>> {
    let fmt = ArchiveFormat::parse(&format)?;
    let out_dir = output_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let files: Vec<PathBuf> = paths
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_file() && is_archive_file(&p.to_string_lossy()))
        .collect();

    if files.is_empty() {
        return Err(AppError::InvalidInput(
            "No supported comic/ebook files provided".to_string(),
        ));
    }

    let mut created = Vec::with_capacity(files.len());
    for file in files {
        let output_path = build_output_path(&file, out_dir.as_deref(), fmt.extension(), true);
        let item = state.tasks.enqueue_task(
            TaskOperation::Convert,
            file.to_string_lossy().to_string(),
            Some(output_path.to_string_lossy().to_string()),
            Some(fmt.extension().to_string()),
            None,
        );
        created.push(item);
    }

    Ok(created)
}

#[tauri::command]
pub fn enqueue_extract(
    state: State<'_, AppState>,
    paths: Vec<String>,
    output_dir: Option<String>,
    mode: Option<ExtractMode>,
) -> AppResult<Vec<TaskItem>> {
    let extract_mode = mode.unwrap_or_else(|| state.config.get().extract_mode);
    let out_base = output_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let files: Vec<PathBuf> = paths
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_file() && is_archive_file(&p.to_string_lossy()))
        .collect();

    if files.is_empty() {
        return Err(AppError::InvalidInput(
            "No supported comic/ebook files provided".to_string(),
        ));
    }

    let mut created = Vec::with_capacity(files.len());
    for file in files {
        let stem = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("extracted");
        let dest = if let Some(ref base) = out_base {
            base.join(stem)
        } else {
            file.parent().unwrap_or_else(|| Path::new(".")).join(stem)
        };
        let item = state.tasks.enqueue_task(
            TaskOperation::Extract,
            file.to_string_lossy().to_string(),
            Some(dest.to_string_lossy().to_string()),
            None,
            Some(extract_mode),
        );
        created.push(item);
    }

    Ok(created)
}

#[tauri::command]
pub fn list_tasks(state: State<'_, AppState>) -> Vec<TaskItem> {
    state.tasks.list_tasks()
}

#[tauri::command]
pub fn pause_task(state: State<'_, AppState>, id: String) {
    state.tasks.pause_task(&id);
}

#[tauri::command]
pub fn resume_task(state: State<'_, AppState>, id: String) {
    state.tasks.resume_task(&id);
}

#[tauri::command]
pub fn retry_task(state: State<'_, AppState>, id: String) -> bool {
    state.tasks.retry_task(&id)
}

#[tauri::command]
pub fn retry_failed_tasks(state: State<'_, AppState>) -> usize {
    state.tasks.retry_failed()
}

#[tauri::command]
pub fn cancel_task(state: State<'_, AppState>, id: String) {
    state.tasks.cancel_task(&id);
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, id: String) {
    state.tasks.delete_task(&id);
}

#[tauri::command]
pub fn pause_all(state: State<'_, AppState>) {
    state.tasks.pause_all();
}

#[tauri::command]
pub fn resume_all(state: State<'_, AppState>) {
    state.tasks.resume_all();
}

#[tauri::command]
pub fn clear_finished_tasks(state: State<'_, AppState>) -> usize {
    state.tasks.clear_finished()
}

#[tauri::command]
pub fn clear_all_tasks(state: State<'_, AppState>) {
    state.tasks.clear_all();
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.config.get()
}

#[tauri::command]
pub fn update_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    effect: State<'_, WindowEffect>,
    settings: AppSettings,
) -> AppResult<AppSettings> {
    let saved = state.config.update(settings)?;
    state.tasks.set_max_concurrent(saved.concurrent_tasks);

    #[cfg(target_os = "windows")]
    if effect.0 == "mica" {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("main") {
            let dark_opt = match saved.theme.as_str() {
                "dark" => Some(true),
                "light" => Some(false),
                _ => None,
            };
            let _ = window_vibrancy::apply_mica(&window, dark_opt);
        }
    }

    let _ = (&app, &effect);
    Ok(saved)
}

#[tauri::command]
pub fn restart_app(app: tauri::AppHandle) {
    app.restart();
}

#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle) -> AppResult<UpdateInfo> {
    let version = format!("v{}", app.package_info().version);
    updater::check_for_updates(&version).await
}
