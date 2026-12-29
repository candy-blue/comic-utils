use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use sevenz_rust::{SevenZArchiveEntry, SevenZReader, SevenZWriter};
use tempfile::TempDir;

use crate::core::utils::{
    atomic_replace, is_image_file, natural_cmp, normalized_rel_key, sanitize_relative_path,
    temp_output_path, unique_output_file,
};
use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

pub fn create_7z(
    images: &[PathBuf],
    output: &Path,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    if images.is_empty() {
        return Err(AppError::InvalidInput("No images found to pack into 7z".to_string()));
    }

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = temp_output_path(output);
    let result = (|| -> AppResult<()> {
        let mut sz = SevenZWriter::create(&tmp_path)
            .map_err(|e| AppError::Archive(format!("Failed to create 7z archive: {e}")))?;

        let total = images.len();
        for (idx, img_path) in images.iter().enumerate() {
            control.check_pause_or_cancel()?;
            let name = img_path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| AppError::InvalidInput("Invalid image filename".to_string()))?;

            let entry = SevenZArchiveEntry::from_path(img_path, name.to_string());
            let mut src = File::open(img_path)?;
            sz.push_archive_entry(entry, Some(&mut src))
                .map_err(|e| AppError::Archive(format!("Failed to write 7z entry '{name}': {e}")))?;
            on_progress(idx + 1, total);
        }

        sz.finish()
            .map_err(|e| AppError::Archive(format!("Failed to finalize 7z archive: {e}")))?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return result;
    }

    atomic_replace(&tmp_path, output)
}

pub fn extract_7z(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    fs::create_dir_all(output_dir)?;

    let mut sz = SevenZReader::open(input, "".into())
        .map_err(|e| AppError::Archive(format!("Failed to open 7z archive: {e}")))?;

    let total = sz
        .archive()
        .files
        .iter()
        .filter(|e| !e.is_directory() && is_image_file(e.name()))
        .count();

    if total == 0 {
        return Err(AppError::Archive(
            "No image files found in 7z archive".to_string(),
        ));
    }

    if mode == ExtractMode::Sequential {
        let temp = TempDir::new()?;
        let mut staged: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut loop_error: Option<AppError> = None;

        let res = sz.for_each_entries(|entry, reader| {
            if let Err(err) = control.check_pause_or_cancel() {
                loop_error = Some(err);
                return Ok(false);
            }
            if entry.is_directory() || !is_image_file(entry.name()) {
                return Ok(true);
            }
            let Some(rel_path) = sanitize_relative_path(entry.name()) else {
                return Ok(true);
            };
            let staged_path = temp.path().join(&rel_path);
            if let Some(parent) = staged_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;
            }
            let mut out_file = File::create(&staged_path)
                .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;
            io::copy(reader, &mut out_file)
                .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;
            staged.push((rel_path, staged_path));
            Ok(true)
        });

        if let Some(err) = loop_error {
            return Err(err);
        }
        res.map_err(|e| AppError::Archive(format!("Failed to extract 7z archive: {e}")))?;

        staged.sort_by(|a, b| {
            let ka = normalized_rel_key(&a.0);
            let kb = normalized_rel_key(&b.0);
            natural_cmp(&ka, &kb)
        });

        let width = staged.len().to_string().len().max(4);
        let total_staged = staged.len();
        for (idx, (rel_path, src)) in staged.into_iter().enumerate() {
            control.check_pause_or_cancel()?;
            let ext = rel_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("jpg")
                .to_ascii_lowercase();
            let dst = output_dir.join(format!("{:0width$}.{ext}", idx + 1));
            fs::copy(src, dst)?;
            on_progress(idx + 1, total_staged);
        }
        return Ok(total_staged);
    }

    let mut extracted = 0usize;
    let mut loop_error: Option<AppError> = None;

    let res = sz.for_each_entries(|entry, reader| {
        if let Err(err) = control.check_pause_or_cancel() {
            loop_error = Some(err);
            return Ok(false);
        }
        if entry.is_directory() || !is_image_file(entry.name()) {
            return Ok(true);
        }
        let Some(rel_path) = sanitize_relative_path(entry.name()) else {
            return Ok(true);
        };

        let dst = match mode {
            ExtractMode::Preserve => {
                let target = output_dir.join(&rel_path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;
                }
                target
            }
            ExtractMode::Flat => {
                let file_name = match rel_path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n,
                    None => return Ok(true),
                };
                let parent_hint = rel_path
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str());
                unique_output_file(output_dir, file_name, parent_hint)
            }
            ExtractMode::Sequential => unreachable!(),
        };

        let mut out_file = File::create(&dst)
            .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;
        io::copy(reader, &mut out_file)
            .map_err(|e| sevenz_rust::Error::Io(e, entry.name().to_string().into()))?;

        extracted += 1;
        on_progress(extracted, total);
        Ok(true)
    });

    if let Some(err) = loop_error {
        return Err(err);
    }

    res.map_err(|e| AppError::Archive(format!("Failed to extract 7z archive: {e}")))?;
    Ok(extracted)
}
