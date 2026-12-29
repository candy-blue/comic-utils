use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use image::{ColorType, DynamicImage, ImageFormat, ImageReader, Rgb, RgbImage};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};
use pdfium_render::prelude::*;

use crate::core::utils::{atomic_replace, temp_output_path};
use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

pub fn create_pdf(
    images: &[PathBuf],
    output: &Path,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    if images.is_empty() {
        return Err(AppError::InvalidInput("No images found to pack into PDF".to_string()));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = temp_output_path(output);
    let result = (|| -> AppResult<()> {
        let mut doc = Document::with_version("1.4");
        let pages_id = doc.new_object_id();
        let mut page_ids = Vec::with_capacity(images.len());
        let total = images.len();

        for (idx, img_path) in images.iter().enumerate() {
            control.check_pause_or_cancel()?;
            let (width, height, img_stream) = build_pdf_image_stream(img_path)?;
            let img_id = doc.add_object(img_stream);

            let content = Content {
                operations: vec![
                    Operation::new("q", vec![]),
                    Operation::new(
                        "cm",
                        vec![
                            (width as f32).into(),
                            0.into(),
                            0.into(),
                            (height as f32).into(),
                            0.into(),
                            0.into(),
                        ],
                    ),
                    Operation::new("Do", vec![Object::Name(b"Im0".to_vec())]),
                    Operation::new("Q", vec![]),
                ],
            };
            let content_bytes = content
                .encode()
                .map_err(|e| AppError::Archive(format!("PDF content encode error: {e}")))?;
            let content_id = doc.add_object(Stream::new(dictionary! {}, content_bytes));

            let resources = dictionary! {
                "XObject" => dictionary! {
                    "Im0" => img_id,
                },
            };

            let page_id = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "MediaBox" => vec![0.into(), 0.into(), (width as f32).into(), (height as f32).into()],
                "Resources" => resources,
                "Contents" => content_id,
            });
            page_ids.push(Object::Reference(page_id));
            on_progress(idx + 1, total);
        }

        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids,
            "Count" => total as i64,
        };
        doc.objects.insert(pages_id, Object::Dictionary(pages));

        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);

        doc.save(&tmp_path)
            .map_err(|e| AppError::Archive(format!("Failed to save PDF: {e}")))?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return result;
    }

    atomic_replace(&tmp_path, output)
}

fn build_pdf_image_stream(path: &Path) -> AppResult<(u32, u32, Stream)> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    // Lossless direct embedding for JPEG images (no recompression).
    if ext == "jpg" || ext == "jpeg" {
        let raw_bytes = fs::read(path)?;
        let reader = ImageReader::new(std::io::Cursor::new(&raw_bytes))
            .with_guessed_format()
            .map_err(|e| AppError::Archive(format!("Failed to inspect JPEG '{}': {e}", path.display())))?;
        let dims = reader
            .into_dimensions()
            .map_err(|e| AppError::Archive(format!("Failed to read JPEG dimensions: {e}")))?;
        let color_space = detect_jpeg_color_space(&raw_bytes);

        let dict = dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => dims.0 as i64,
            "Height" => dims.1 as i64,
            "ColorSpace" => color_space,
            "BitsPerComponent" => 8,
            "Filter" => "DCTDecode",
        };
        return Ok((dims.0, dims.1, Stream::new(dict, raw_bytes)));
    }

    // For PNG/WebP/GIF/BMP: decode pixels and embed with lossless FlateDecode.
    let img = image::open(path)
        .map_err(|e| AppError::Archive(format!("Failed to decode image '{}': {e}", path.display())))?;
    let (w, h) = (img.width(), img.height());

    let (raw_pixels, color_space) = match img.color() {
        ColorType::L8 => (img.into_luma8().into_raw(), "DeviceGray"),
        ColorType::La8 | ColorType::Rgba8 | ColorType::La16 | ColorType::Rgba16 | ColorType::Rgba32F => {
            let rgba = img.into_rgba8();
            let mut rgb = RgbImage::new(w, h);
            for (x, y, px) in rgba.enumerate_pixels() {
                let a = px[3] as f32 / 255.0;
                let blend = |fg: u8| -> u8 {
                    (fg as f32 * a + 255.0 * (1.0 - a)).round().clamp(0.0, 255.0) as u8
                };
                rgb.put_pixel(x, y, Rgb([blend(px[0]), blend(px[1]), blend(px[2])]));
            }
            (rgb.into_raw(), "DeviceRGB")
        }
        _ => (img.into_rgb8().into_raw(), "DeviceRGB"),
    };

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&raw_pixels)?;
    let compressed = encoder.finish()?;

    let dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => w as i64,
        "Height" => h as i64,
        "ColorSpace" => color_space,
        "BitsPerComponent" => 8,
        "Filter" => "FlateDecode",
    };

    Ok((w, h, Stream::new(dict, compressed)))
}

fn detect_jpeg_color_space(bytes: &[u8]) -> &'static str {
    // Scan JPEG SOF markers (0xFFC0..=0xFFC3) for component count.
    let mut i = 2usize;
    while i + 9 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        let marker = bytes[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if matches!(marker, 0xC0 | 0xC1 | 0xC2 | 0xC3) {
            let components = bytes[i + 9];
            return match components {
                1 => "DeviceGray",
                4 => "DeviceCMYK",
                _ => "DeviceRGB",
            };
        }
        if i + 3 >= bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
        if seg_len < 2 {
            break;
        }
        i += 2 + seg_len;
    }
    "DeviceRGB"
}

pub fn detect_pdfium() -> Option<PathBuf> {
    let lib_name = if cfg!(target_os = "windows") {
        "pdfium.dll"
    } else if cfg!(target_os = "macos") {
        "libpdfium.dylib"
    } else {
        "libpdfium.so"
    };

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let candidates = [
                exe_dir.join(lib_name),
                exe_dir.join("resources").join(lib_name),
                exe_dir.join("libs").join(lib_name),
            ];
            for candidate in candidates {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join(lib_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}

pub fn extract_pdf(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    fs::create_dir_all(output_dir)?;

    if let Some(pdfium_path) = detect_pdfium() {
        if let Some(dir) = pdfium_path.parent() {
            if let Ok(bindings) = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(dir)) {
                let pdfium = Pdfium::new(bindings);
                return extract_pdf_with_pdfium(&pdfium, input, output_dir, mode, control, on_progress);
            }
        }
    }

    if let Ok(bindings) = Pdfium::bind_to_system_library() {
        let pdfium = Pdfium::new(bindings);
        return extract_pdf_with_pdfium(&pdfium, input, output_dir, mode, control, on_progress);
    }

    // Pure-Rust fallback via lopdf (lossless extraction for DCTDecode/FlateDecode image XObjects).
    extract_pdf_with_lopdf(input, output_dir, mode, control, on_progress)
}

fn extract_pdf_with_pdfium(
    pdfium: &Pdfium,
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    let document = pdfium
        .load_pdf_from_file(input, None)
        .map_err(|e| AppError::Archive(format!("PDFium failed to open PDF: {e}")))?;

    let total_pages = document.pages().len() as usize;
    if total_pages == 0 {
        return Err(AppError::Archive("PDF has no pages".to_string()));
    }

    let mut extracted = 0usize;
    for (page_idx, page) in document.pages().iter().enumerate() {
        control.check_pause_or_cancel()?;
        let mut page_images = 0usize;

        for obj in page.objects().iter() {
            if let Some(img_obj) = obj.as_image_object() {
                if let Ok(raw_img) = img_obj.get_raw_image() {
                    page_images += 1;
                    extracted += 1;
                    let filename = if mode == ExtractMode::Sequential {
                        format!("{extracted:04}.png")
                    } else {
                        format!("page{:04}_img{:02}.png", page_idx + 1, page_images)
                    };
                    let out_path = output_dir.join(filename);
                    raw_img
                        .save_with_format(&out_path, ImageFormat::Png)
                        .map_err(|e| AppError::Archive(format!("Failed to save PDF image: {e}")))?;
                }
            }
        }

        // If page contains no standalone extractable image objects, render the full page.
        if page_images == 0 {
            let config = PdfRenderConfig::new()
                .set_target_width(1800)
                .set_maximum_height(2600);
            let bitmap = page
                .render_with_config(&config)
                .map_err(|e| AppError::Archive(format!("PDFium render error: {e}")))?;
            let img: DynamicImage = bitmap.as_image();
            extracted += 1;
            let filename = if mode == ExtractMode::Sequential {
                format!("{extracted:04}.png")
            } else {
                format!("page{:04}.png", page_idx + 1)
            };
            let out_path = output_dir.join(filename);
            img.save_with_format(&out_path, ImageFormat::Png)
                .map_err(|e| AppError::Archive(format!("Failed to save rendered PDF page: {e}")))?;
        }

        on_progress(page_idx + 1, total_pages);
    }

    Ok(extracted)
}

fn extract_pdf_with_lopdf(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    let doc = Document::load(input)
        .map_err(|e| AppError::Archive(format!("Failed to parse PDF with lopdf: {e}")))?;
    let pages = doc.get_pages();
    let total_pages = pages.len();
    if total_pages == 0 {
        return Err(AppError::Archive("PDF has no pages".to_string()));
    }

    let mut extracted = 0usize;
    for (page_idx, (_page_num, page_id)) in pages.into_iter().enumerate() {
        control.check_pause_or_cancel()?;
        let mut page_img_idx = 0usize;

        let Ok(page_dict) = doc.get_dictionary(page_id) else {
            on_progress(page_idx + 1, total_pages);
            continue;
        };
        let resources_dict = match page_dict.get(b"Resources") {
            Ok(Object::Reference(r)) => doc.get_dictionary(*r).ok(),
            Ok(Object::Dictionary(d)) => Some(d),
            _ => None,
        };
        let Some(resources) = resources_dict else {
            on_progress(page_idx + 1, total_pages);
            continue;
        };
        let xobjects_dict = match resources.get(b"XObject") {
            Ok(Object::Reference(r)) => doc.get_dictionary(*r).ok(),
            Ok(Object::Dictionary(d)) => Some(d),
            _ => None,
        };
        let Some(xobjects) = xobjects_dict else {
            on_progress(page_idx + 1, total_pages);
            continue;
        };

        for (_name, obj) in xobjects.iter() {
            let Ok(obj_ref) = obj.as_reference() else {
                continue;
            };
            let Ok(stream) = doc.get_object(obj_ref).and_then(Object::as_stream) else {
                continue;
            };
            let is_image = stream
                .dict
                .get(b"Subtype")
                .and_then(Object::as_name)
                .map(|n| n == b"Image")
                .unwrap_or(false);
            if !is_image {
                continue;
            }

            let filter_name = stream.dict.get(b"Filter").ok().and_then(|f| match f {
                Object::Name(n) => Some(n.as_slice()),
                Object::Array(arr) => arr.last().and_then(|v| v.as_name().ok()),
                _ => None,
            });

            match filter_name {
                Some(b"DCTDecode") => {
                    page_img_idx += 1;
                    extracted += 1;
                    let filename = if mode == ExtractMode::Sequential {
                        format!("{extracted:04}.jpg")
                    } else {
                        format!("page{:04}_img{:02}.jpg", page_idx + 1, page_img_idx)
                    };
                    let out_path = output_dir.join(filename);
                    fs::write(out_path, &stream.content)?;
                }
                Some(b"FlateDecode") => {
                    let width = stream.dict.get(b"Width").and_then(Object::as_i64).unwrap_or(0) as u32;
                    let height = stream.dict.get(b"Height").and_then(Object::as_i64).unwrap_or(0) as u32;
                    let bpc = stream.dict.get(b"BitsPerComponent").and_then(Object::as_i64).unwrap_or(8);
                    let color_space = stream
                        .dict
                        .get(b"ColorSpace")
                        .and_then(Object::as_name)
                        .unwrap_or(b"DeviceRGB");

                    if width == 0 || height == 0 || bpc != 8 {
                        continue;
                    }

                    let mut decoder = ZlibDecoder::new(stream.content.as_slice());
                    let mut raw = Vec::new();
                    if std::io::Read::read_to_end(&mut decoder, &mut raw).is_err() {
                        continue;
                    }

                    let expected_rgb = (width as usize) * (height as usize) * 3;
                    let expected_gray = (width as usize) * (height as usize);
                    let img_opt = if color_space == b"DeviceGray" && raw.len() == expected_gray {
                        image::GrayImage::from_raw(width, height, raw).map(DynamicImage::ImageLuma8)
                    } else if raw.len() == expected_rgb {
                        RgbImage::from_raw(width, height, raw).map(DynamicImage::ImageRgb8)
                    } else {
                        None
                    };

                    if let Some(img) = img_opt {
                        page_img_idx += 1;
                        extracted += 1;
                        let filename = if mode == ExtractMode::Sequential {
                            format!("{extracted:04}.png")
                        } else {
                            format!("page{:04}_img{:02}.png", page_idx + 1, page_img_idx)
                        };
                        let out_path = output_dir.join(filename);
                        img.save_with_format(&out_path, ImageFormat::Png)
                            .map_err(|e| AppError::Archive(format!("Failed to save extracted PNG: {e}")))?;
                    }
                }
                _ => {}
            }
        }

        on_progress(page_idx + 1, total_pages);
    }

    if extracted == 0 {
        return Err(AppError::ExternalToolMissing(
            "未检测到 pdfium.dll，且内置纯 Rust 解析器无法从该 PDF 提取图像（可能使用了 JBIG2/JPX 编码或矢量内容）。请将 pdfium.dll 放在程序同目录后重试。 / pdfium.dll not found and fallback extractor found no JPEG/Flate images. Place pdfium.dll beside the executable for full PDF support."
                .to_string(),
        ));
    }

    Ok(extracted)
}
