use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::core::archive::zip_cbz::extract_zip;
use crate::core::utils::{atomic_replace, is_precompressed_image, temp_output_path, xml_escape};
use crate::error::{AppError, AppResult};
use crate::models::{ExtractMode, TaskControl};

fn image_mime(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("bmp") => "image/bmp",
        _ => "image/jpeg",
    }
}

pub fn create_epub(
    title: &str,
    images: &[PathBuf],
    output: &Path,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<()> {
    if images.is_empty() {
        return Err(AppError::InvalidInput("No images found to pack into EPUB".to_string()));
    }

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = temp_output_path(output);
    let safe_title = xml_escape(title);
    let uid = uuid::Uuid::new_v4().to_string();

    let result = (|| -> AppResult<()> {
        let file = File::create(&tmp_path)?;
        let mut writer = ZipWriter::new(file);

        // 1. mimetype MUST be the first entry and stored uncompressed per EPUB spec.
        let stored_opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let deflated_opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        writer
            .start_file("mimetype", stored_opts)
            .map_err(|e| AppError::Archive(format!("EPUB mimetype error: {e}")))?;
        writer.write_all(b"application/epub+zip")?;

        // 2. META-INF/container.xml
        let container_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;
        writer
            .start_file("META-INF/container.xml", deflated_opts)
            .map_err(|e| AppError::Archive(format!("EPUB container error: {e}")))?;
        writer.write_all(container_xml.as_bytes())?;

        // 3. Images + XHTML pages
        let total = images.len();
        let mut manifest_items = String::new();
        let mut spine_refs = String::new();

        for (idx, img_path) in images.iter().enumerate() {
            control.check_pause_or_cancel()?;
            let raw_ext = img_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("jpg")
                .to_ascii_lowercase();
            let safe_img_name = format!("img_{:04}.{raw_ext}", idx + 1);
            let mime = image_mime(img_path);

            let img_opts = if is_precompressed_image(img_path) {
                stored_opts
            } else {
                deflated_opts
            };

            writer
                .start_file(format!("OEBPS/images/{safe_img_name}"), img_opts)
                .map_err(|e| AppError::Archive(format!("EPUB image write error: {e}")))?;
            let mut src = File::open(img_path)?;
            io::copy(&mut src, &mut writer)?;

            let page_name = format!("page_{:04}.xhtml", idx + 1);
            let xhtml = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>{safe_title} - {page_num}</title></head>
<body style="margin:0;padding:0;text-align:center;background:#000;">
  <div><img src="images/{safe_img_name}" alt="page {page_num}" style="max-width:100%;height:auto;" /></div>
</body>
</html>"#,
                page_num = idx + 1
            );
            writer
                .start_file(format!("OEBPS/{page_name}"), deflated_opts)
                .map_err(|e| AppError::Archive(format!("EPUB page write error: {e}")))?;
            writer.write_all(xhtml.as_bytes())?;

            manifest_items.push_str(&format!(
                "    <item id=\"img_{idx}\" href=\"images/{safe_img_name}\" media-type=\"{mime}\"/>\n"
            ));
            manifest_items.push_str(&format!(
                "    <item id=\"page_{idx}\" href=\"{page_name}\" media-type=\"application/xhtml+xml\"/>\n"
            ));
            spine_refs.push_str(&format!("    <itemref idref=\"page_{idx}\"/>\n"));

            on_progress(idx + 1, total);
        }

        // 4. OEBPS/content.opf
        let opf = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="uid" version="2.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:{uid}</dc:identifier>
    <dc:title>{safe_title}</dc:title>
    <dc:language>zh-CN</dc:language>
  </metadata>
  <manifest>
{manifest_items}    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
  </manifest>
  <spine toc="ncx">
{spine_refs}  </spine>
</package>"#
        );
        writer
            .start_file("OEBPS/content.opf", deflated_opts)
            .map_err(|e| AppError::Archive(format!("EPUB opf error: {e}")))?;
        writer.write_all(opf.as_bytes())?;

        // 5. OEBPS/toc.ncx
        let ncx = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
  <head><meta name="dtb:uid" content="urn:uuid:{uid}"/></head>
  <docTitle><text>{safe_title}</text></docTitle>
  <navMap>
    <navPoint id="navPoint-1" playOrder="1">
      <navLabel><text>{safe_title}</text></navLabel>
      <content src="page_0001.xhtml"/>
    </navPoint>
  </navMap>
</ncx>"#
        );
        writer
            .start_file("OEBPS/toc.ncx", deflated_opts)
            .map_err(|e| AppError::Archive(format!("EPUB toc error: {e}")))?;
        writer.write_all(ncx.as_bytes())?;

        writer
            .finish()
            .map_err(|e| AppError::Archive(format!("Failed to finalize EPUB: {e}")))?
            .flush()?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return result;
    }

    atomic_replace(&tmp_path, output)
}

pub fn extract_epub(
    input: &Path,
    output_dir: &Path,
    mode: ExtractMode,
    control: &TaskControl,
    on_progress: &dyn Fn(usize, usize),
) -> AppResult<usize> {
    extract_zip(input, output_dir, mode, control, on_progress)
}
