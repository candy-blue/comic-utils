use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;
use walkdir::WalkDir;

use crate::core::utils::{is_image_file, natural_cmp, normalized_rel_key, unique_output_file};
use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn detect_rar_tool() -> Option<(String, PathBuf)> {
    for candidate in ["unrar", "UnRAR.exe", "7z", "7z.exe"] {
        if let Some(found) = find_in_path(candidate) {
            let label = if candidate.to_ascii_lowercase().contains("unrar") {
                "UnRAR"
            } else {
                "7-Zip"
            };
            return Some((label.to_string(), found));
        }
    }

    #[cfg(target_os = "windows")]
    {
        let common = [
            ("UnRAR", r"C:\Program Files\WinRAR\UnRAR.exe"),
            ("UnRAR", r"C:\Program Files (x86)\WinRAR\UnRAR.exe"),
            ("7-Zip", r"C:\Program Files\7-Zip\7z.exe"),
            ("7-Zip", r"C:\Program Files (x86)\7-Zip\7z.exe"),
        ];
        for (name, path) in common {
            let p = PathBuf::from(path);
            if p.is_file() {
                return Some((name.to_string(), p));
            }
        }
    }

    None
}

fn find_in_path(bin: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn extract_rar(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    let Some((tool_name, tool_path)) = detect_rar_tool() else {
        return Err(AppError::ExternalToolMissing(
            "未检测到 UnRAR 或 7-Zip，无法解压 RAR/CBR 文件。请安装 WinRAR 或 7-Zip 并确保已加入系统 PATH。 / UnRAR or 7-Zip not found. Install WinRAR or 7-Zip to extract RAR/CBR archives."
                .to_string(),
        ));
    };

    control.check_pause_or_cancel()?;
    let temp = TempDir::new()?;
    let temp_str = temp.path().to_string_lossy().to_string();
    let input_str = input.to_string_lossy().to_string();

    let mut cmd = Command::new(&tool_path);
    if tool_name == "UnRAR" {
        cmd.args(["x", "-o+", "-y", &input_str, &format!("{temp_str}\\")]);
    } else {
        cmd.args(["x", "-y", &format!("-o{temp_str}"), &input_str]);
    }

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .map_err(|e| AppError::Archive(format!("Failed to run {tool_name}: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::Archive(format!(
            "{tool_name} extraction failed: {}",
            stderr.trim()
        )));
    }

    fs::create_dir_all(output_dir)?;

    let mut image_entries: Vec<(PathBuf, PathBuf)> = WalkDir::new(temp.path())
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file() && is_image_file(&e.file_name().to_string_lossy()))
        .filter_map(|e| {
            let abs = e.path().to_path_buf();
            let rel = abs.strip_prefix(temp.path()).ok()?.to_path_buf();
            Some((rel, abs))
        })
        .collect();

    let total = image_entries.len();
    if total == 0 {
        return Err(AppError::Archive(
            "No image files found in RAR archive".to_string(),
        ));
    }

    image_entries.sort_by(|a, b| {
        let ka = normalized_rel_key(&a.0);
        let kb = normalized_rel_key(&b.0);
        natural_cmp(&ka, &kb)
    });

    let width = total.to_string().len().max(4);
    let mut extracted = 0usize;

    for (idx, (rel_path, src)) in image_entries.into_iter().enumerate() {
        control.check_pause_or_cancel()?;
        let dst = match mode {
            ExtractMode::Preserve => {
                let target = output_dir.join(&rel_path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                target
            }
            ExtractMode::Flat => {
                let file_name = rel_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("image.jpg");
                let parent_hint = rel_path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str());
                unique_output_file(output_dir, file_name, parent_hint)
            }
            ExtractMode::Sequential => {
                let ext = rel_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("jpg")
                    .to_ascii_lowercase();
                output_dir.join(format!("{:0width$}.{ext}", idx + 1))
            }
        };
        fs::copy(src, dst)?;
        extracted += 1;
        on_progress(idx + 1, total);
    }

    Ok(extracted)
}
