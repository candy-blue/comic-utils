use std::fs;
use std::path::Path;

use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

/// Pure-Rust PalmDB/MOBI image record extractor.
/// Scans PalmDB records for embedded JPEG / PNG / GIF images and writes them sequentially.
pub fn extract_mobi(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    let data = fs::read(input)?;
    if data.len() < 78 {
        return Err(AppError::Archive("Invalid MOBI/PalmDB file (too short)".to_string()));
    }

    let num_records = u16::from_be_bytes([data[76], data[77]]) as usize;
    let table_end = 78 + num_records * 8;
    if num_records == 0 || data.len() < table_end {
        return Err(AppError::Archive("Invalid MOBI record table".to_string()));
    }

    let mut offsets = Vec::with_capacity(num_records);
    for i in 0..num_records {
        let pos = 78 + i * 8;
        let offset = u32::from_be_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
        offsets.push(offset);
    }

    fs::create_dir_all(output_dir)?;

    let mut extracted = 0usize;
    for i in 0..num_records {
        control.check_pause_or_cancel()?;
        let start = offsets[i];
        let end = if i + 1 < num_records {
            offsets[i + 1]
        } else {
            data.len()
        };
        if start >= end || end > data.len() {
            on_progress(i + 1, num_records);
            continue;
        }

        let record = &data[start..end];
        if record.len() < 512 {
            on_progress(i + 1, num_records);
            continue;
        }

        let ext = detect_image_magic(record);
        if let Some(ext) = ext {
            extracted += 1;
            let filename = if mode == ExtractMode::Sequential {
                format!("{extracted:04}.{ext}")
            } else {
                format!("img_{extracted:04}.{ext}")
            };
            let out_path = output_dir.join(filename);
            fs::write(out_path, record)?;
        }

        on_progress(i + 1, num_records);
    }

    if extracted == 0 {
        return Err(AppError::Archive(
            "No extractable images found in MOBI file (DRM-protected or text-only?)".to_string(),
        ));
    }

    Ok(extracted)
}

fn detect_image_magic(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        Some("jpg")
    } else if bytes.len() >= 8
        && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
    {
        Some("png")
    } else if bytes.len() >= 4 && (&bytes[..4] == b"GIF8") {
        Some("gif")
    } else {
        None
    }
}
