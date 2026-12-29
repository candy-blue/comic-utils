use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::core::utils::{
    atomic_replace, is_image_file, is_precompressed_image, natural_cmp, normalized_rel_key,
    sanitize_relative_path, temp_output_path, unique_output_file,
};
use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

pub fn create_zip(
    images: &[PathBuf],
    output: &Path,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    if images.is_empty() {
        return Err(AppError::InvalidInput("No images found to archive".to_string()));
    }

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = temp_output_path(output);
    let result = (|| -> AppResult<()> {
        let file = File::create(&tmp_path)?;
        let mut writer = ZipWriter::new(file);
        let total = images.len();

        for (idx, img_path) in images.iter().enumerate() {
            control.check_pause_or_cancel()?;
            let name = img_path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| AppError::InvalidInput("Invalid image filename".to_string()))?;

            let method = if is_precompressed_image(img_path) {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            };

            let options = SimpleFileOptions::default().compression_method(method);
            writer
                .start_file(name, options)
                .map_err(|e| AppError::Archive(format!("Failed to add ZIP entry '{name}': {e}")))?;

            let mut src = File::open(img_path)?;
            io::copy(&mut src, &mut writer)?;
            on_progress(idx + 1, total);
        }

        writer
            .finish()
            .map_err(|e| AppError::Archive(format!("Failed to finalize ZIP: {e}")))?
            .flush()?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return result;
    }

    atomic_replace(&tmp_path, output)
}

pub fn extract_zip(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    let file = File::open(input)?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| AppError::Archive(format!("Failed to open archive: {e}")))?;

    fs::create_dir_all(output_dir)?;

    let mut image_entries: Vec<(usize, PathBuf)> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| AppError::Archive(format!("Failed to read archive entry: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name();
        if name.starts_with("__MACOSX/") || name.contains("/__MACOSX/") {
            continue;
        }
        if is_image_file(name) {
            if let Some(rel) = sanitize_relative_path(name) {
                image_entries.push((i, rel));
            }
        }
    }

    let total = image_entries.len();
    if total == 0 {
        return Err(AppError::Archive(
            "No image files found in archive".to_string(),
        ));
    }

    image_entries.sort_by(|a, b| {
        let ka = normalized_rel_key(&a.1);
        let kb = normalized_rel_key(&b.1);
        natural_cmp(&ka, &kb)
    });

    let width = total.to_string().len().max(4);
    let mut extracted = 0usize;

    for (idx, (entry_index, rel_path)) in image_entries.into_iter().enumerate() {
        control.check_pause_or_cancel()?;
        let mut entry = archive
            .by_index(entry_index)
            .map_err(|e| AppError::Archive(format!("Failed to extract archive entry: {e}")))?;

        let dst = match mode {
            ExtractMode::Preserve => {
                let target = output_dir.join(&rel_path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                target
            }
            ExtractMode::Flat => {
                let file_name = match rel_path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n,
                    None => continue,
                };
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

        let mut out_file = File::create(&dst)?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = entry.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out_file.write_all(&buf[..n])?;
        }
        extracted += 1;
        on_progress(idx + 1, total);
    }

    Ok(extracted)
}
