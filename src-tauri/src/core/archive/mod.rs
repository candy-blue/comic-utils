pub mod epub;
pub mod mobi;
pub mod pdf;
pub mod rar;
pub mod sevenz;
pub mod zip_cbz;

use std::path::Path;
use tempfile::TempDir;

use crate::core::utils::collect_images_sorted;
use crate::error::{AppError, AppResult};
use crate::models::{ArchiveFormat, ExtractMode, TaskControl};

pub fn create_archive(
    source_dir: &Path,
    output_path: &Path,
    fmt: ArchiveFormat,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    let images = collect_images_sorted(source_dir)?;
    if images.is_empty() {
        return Err(AppError::InvalidInput(format!(
            "No images found in folder: {}",
            source_dir.display()
        )));
    }

    let title = source_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Comic");

    match fmt {
        ArchiveFormat::Cbz | ArchiveFormat::Zip => {
            zip_cbz::create_zip(&images, output_path, control, on_progress)
        }
        ArchiveFormat::Epub => epub::create_epub(title, &images, output_path, control, on_progress),
        ArchiveFormat::SevenZ => sevenz::create_7z(&images, output_path, control, on_progress),
        ArchiveFormat::Pdf => pdf::create_pdf(&images, output_path, control, on_progress),
    }
}

pub fn extract_archive(
    input_path: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    if !input_path.exists() {
        return Err(AppError::InvalidInput(format!(
            "File not found: {}",
            input_path.display()
        )));
    }

    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "zip" | "cbz" => zip_cbz::extract_zip(input_path, output_dir, mode, control, on_progress),
        "epub" => epub::extract_epub(input_path, output_dir, mode, control, on_progress),
        "7z" | "cb7" => sevenz::extract_7z(input_path, output_dir, mode, control, on_progress),
        "pdf" => pdf::extract_pdf(input_path, output_dir, mode, control, on_progress),
        "rar" | "cbr" => rar::extract_rar(input_path, output_dir, mode, control, on_progress),
        "mobi" => mobi::extract_mobi(input_path, output_dir, mode, control, on_progress),
        other => Err(AppError::UnsupportedFormat(other.to_string())),
    }
}

pub fn convert_archive(
    input_path: &Path,
    output_path: &Path,
    fmt: ArchiveFormat,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    let temp = TempDir::new()?;

    // Stage 1: Extract sequentially so nested multi-chapter archives preserve exact natural order
    extract_archive(
        input_path,
        temp.path(),
        ExtractMode::Sequential,
        control,
        &|cur, tot| {
            let scaled = if tot > 0 { (cur * 50) / tot } else { 0 };
            on_progress(scaled, 100);
        },
    )?;

    control.check_pause_or_cancel()?;

    // Stage 2: Repack (50..100%)
    let images = collect_images_sorted(temp.path())?;
    if images.is_empty() {
        return Err(AppError::Archive(
            "No images extracted from source archive".to_string(),
        ));
    }

    let title = input_path
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("Comic");

    let pack_progress = |cur: usize, tot: usize| {
        let scaled = 50 + if tot > 0 { (cur * 50) / tot } else { 0 };
        on_progress(scaled.min(100), 100);
    };

    match fmt {
        ArchiveFormat::Cbz | ArchiveFormat::Zip => {
            zip_cbz::create_zip(&images, output_path, control, &pack_progress)
        }
        ArchiveFormat::Epub => epub::create_epub(title, &images, output_path, control, &pack_progress),
        ArchiveFormat::SevenZ => sevenz::create_7z(&images, output_path, control, &pack_progress),
        ArchiveFormat::Pdf => pdf::create_pdf(&images, output_path, control, &pack_progress),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::utils::is_image_file;
    use image::{ImageFormat, Rgb, RgbImage};
    use std::fs::File;
    use std::io::Write;
    use walkdir::WalkDir;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    fn create_sample_images(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut paths = Vec::new();
        let img1 = RgbImage::from_fn(64, 96, |x, y| {
            Rgb([(x * 3) as u8, (y * 2) as u8, 180])
        });
        let p1 = dir.join("page1.jpg");
        img1.save_with_format(&p1, ImageFormat::Jpeg).unwrap();
        paths.push(p1);

        let img2 = RgbImage::from_fn(80, 60, |x, y| {
            Rgb([220, (x * 2) as u8, (y * 3) as u8])
        });
        let p2 = dir.join("page2.png");
        img2.save_with_format(&p2, ImageFormat::Png).unwrap();
        paths.push(p2);

        paths
    }

    #[test]
    fn test_round_trip_all_write_formats() {
        let src_dir = TempDir::new().unwrap();
        let out_dir = TempDir::new().unwrap();
        let expected = create_sample_images(src_dir.path());
        let control = TaskControl::new();

        for fmt in [
            ArchiveFormat::Cbz,
            ArchiveFormat::Zip,
            ArchiveFormat::Epub,
            ArchiveFormat::SevenZ,
            ArchiveFormat::Pdf,
        ] {
            let archive_path = out_dir.path().join(format!("sample.{}", fmt.extension()));
            create_archive(src_dir.path(), &archive_path, fmt, &control, &|_, _| {})
                .unwrap_or_else(|e| panic!("create_archive failed for {:?}: {e}", fmt));
            assert!(archive_path.exists());

            let extract_dir = TempDir::new().unwrap();
            let count = extract_archive(
                &archive_path,
                extract_dir.path(),
                ExtractMode::Preserve,
                &control,
                &|_, _| {},
            )
            .unwrap_or_else(|e| panic!("extract_archive failed for {:?}: {e}", fmt));
            assert_eq!(count, expected.len(), "count mismatch for {:?}", fmt);

            let extracted_imgs: Vec<_> = WalkDir::new(extract_dir.path())
                .into_iter()
                .flatten()
                .filter(|e| {
                    e.file_type().is_file() && is_image_file(&e.file_name().to_string_lossy())
                })
                .map(|e| e.path().to_path_buf())
                .collect();
            assert_eq!(extracted_imgs.len(), expected.len());
            for img_path in extracted_imgs {
                let decoded = image::open(&img_path)
                    .unwrap_or_else(|e| panic!("decode failed for {:?}: {e}", img_path));
                assert!(decoded.width() > 0 && decoded.height() > 0);
            }
        }
    }

    #[test]
    fn test_extract_modes_nested_zip() {
        let work = TempDir::new().unwrap();
        let zip_path = work.path().join("nested.cbz");
        let file = File::create(&zip_path).unwrap();
        let mut writer = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

        for entry in ["ch02/001.jpg", "ch01/002.jpg", "extra/cover.png", "ch01/001.jpg"] {
            writer.start_file(entry, opts).unwrap();
            writer.write_all(b"imgdata").unwrap();
        }
        writer.finish().unwrap();

        let control = TaskControl::new();

        // 1. Preserve (default)
        let dir_preserve = TempDir::new().unwrap();
        extract_archive(&zip_path, dir_preserve.path(), ExtractMode::Preserve, &control, &|_, _| {})
            .unwrap();
        assert!(dir_preserve.path().join("ch01/001.jpg").is_file());
        assert!(dir_preserve.path().join("ch01/002.jpg").is_file());
        assert!(dir_preserve.path().join("ch02/001.jpg").is_file());
        assert!(dir_preserve.path().join("extra/cover.png").is_file());

        // 2. Flat
        let dir_flat = TempDir::new().unwrap();
        extract_archive(&zip_path, dir_flat.path(), ExtractMode::Flat, &control, &|_, _| {})
            .unwrap();
        assert!(dir_flat.path().join("001.jpg").is_file());
        assert!(dir_flat.path().join("002.jpg").is_file());
        assert!(dir_flat.path().join("ch02_001.jpg").is_file());
        assert!(dir_flat.path().join("cover.png").is_file());

        // 3. Sequential (natural path order: ch01/001, ch01/002, ch02/001, extra/cover.png)
        let dir_seq = TempDir::new().unwrap();
        extract_archive(&zip_path, dir_seq.path(), ExtractMode::Sequential, &control, &|_, _| {})
            .unwrap();
        assert!(dir_seq.path().join("0001.jpg").is_file());
        assert!(dir_seq.path().join("0002.jpg").is_file());
        assert!(dir_seq.path().join("0003.jpg").is_file());
        assert!(dir_seq.path().join("0004.png").is_file());
    }

    #[test]
    fn test_task_control_cancellation() {
        let src_dir = TempDir::new().unwrap();
        let out_dir = TempDir::new().unwrap();
        create_sample_images(src_dir.path());
        let control = TaskControl::new();
        control.cancel();

        let archive_path = out_dir.path().join("cancelled.cbz");
        let err = create_archive(src_dir.path(), &archive_path, ArchiveFormat::Cbz, &control, &|_, _| {})
            .unwrap_err();
        assert!(matches!(err, AppError::Cancelled));
        assert!(!archive_path.exists());
    }
}
