use std::cmp::Ordering;
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

use crate::error::{AppError, AppResult};
use crate::models::ConflictPolicy;

pub const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp"];
pub const ARCHIVE_EXTENSIONS: &[&str] = &[
    "zip", "cbz", "rar", "cbr", "7z", "cb7", "epub", "mobi", "pdf",
];

pub fn is_image_file(name_or_path: &str) -> bool {
    Path::new(name_or_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| IMAGE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn is_archive_file(name_or_path: &str) -> bool {
    Path::new(name_or_path)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ARCHIVE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn is_precompressed_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "webp" | "gif"
            )
        })
        .unwrap_or(false)
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ab = a.bytes().peekable();
    let mut bb = b.bytes().peekable();

    loop {
        match (ab.peek().copied(), bb.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ac), Some(bc)) if ac.is_ascii_digit() && bc.is_ascii_digit() => {
                let mut a_digits = Vec::new();
                while let Some(d) = ab.peek().copied() {
                    if d.is_ascii_digit() {
                        a_digits.push(d);
                        ab.next();
                    } else {
                        break;
                    }
                }
                let mut b_digits = Vec::new();
                while let Some(d) = bb.peek().copied() {
                    if d.is_ascii_digit() {
                        b_digits.push(d);
                        bb.next();
                    } else {
                        break;
                    }
                }

                let a_trim = trim_leading_zeros(&a_digits);
                let b_trim = trim_leading_zeros(&b_digits);

                let ord = a_trim.len().cmp(&b_trim.len()).then_with(|| a_trim.cmp(b_trim));
                if ord != Ordering::Equal {
                    return ord;
                }
                // Preserve deterministic tie-breaking on leading zero count
                let zero_ord = a_digits.len().cmp(&b_digits.len());
                if zero_ord != Ordering::Equal {
                    return zero_ord;
                }
            }
            (Some(ac), Some(bc)) => {
                let ord = ac.to_ascii_lowercase().cmp(&bc.to_ascii_lowercase());
                if ord != Ordering::Equal {
                    return ord;
                }
                ab.next();
                bb.next();
            }
        }
    }
}

fn trim_leading_zeros(digits: &[u8]) -> &[u8] {
    let first_nonzero = digits.iter().position(|&b| b != b'0').unwrap_or(digits.len());
    &digits[first_nonzero..]
}

pub fn collect_images_sorted(dir: &Path) -> AppResult<Vec<PathBuf>> {
    if !dir.exists() {
        return Err(AppError::InvalidInput(format!(
            "Directory not found: {}",
            dir.display()
        )));
    }
    if !dir.is_dir() {
        return Err(AppError::InvalidInput(format!(
            "Path is not a directory: {}",
            dir.display()
        )));
    }

    let mut images = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if is_image_file(name) {
                    images.push(path);
                }
            }
        }
    }

    images.sort_by(|a, b| {
        let an = a.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let bn = b.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        natural_cmp(an, bn)
    });

    Ok(images)
}

pub fn folder_has_direct_images(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if is_image_file(name) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn collect_pack_folders(paths: &[PathBuf], recursive: bool) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for root in paths {
        if !root.is_dir() {
            continue;
        }
        if recursive {
            let mut found_any = false;
            for entry in WalkDir::new(root).follow_links(false).into_iter().flatten() {
                if entry.file_type().is_dir() && folder_has_direct_images(entry.path()) {
                    result.push(entry.path().to_path_buf());
                    found_any = true;
                }
            }
            if !found_any {
                result.push(root.clone());
            }
        } else {
            result.push(root.clone());
        }
    }
    result
}

pub fn build_output_path(
    source: &Path,
    output_dir: Option<&Path>,
    fmt: &str,
    is_archive: bool,
) -> PathBuf {
    let ext = fmt.trim().trim_start_matches('.').to_ascii_lowercase();
    let base_name = if is_archive {
        source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output")
    } else {
        source
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("output")
    };
    let output_name = format!("{base_name}.{ext}");

    if let Some(out_dir) = output_dir {
        out_dir.join(&output_name)
    } else {
        source
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&output_name)
    }
}

pub enum ConflictResolution {
    Use(PathBuf),
    Skip,
}

pub fn dir_has_entries(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    fs::read_dir(dir)
        .map(|mut entries| entries.next().is_some())
        .unwrap_or(false)
}

pub fn resolve_conflict_path(
    target: &Path,
    source: &Path,
    is_dir: bool,
    policy: ConflictPolicy,
    reserved: &HashSet<PathBuf>,
) -> ConflictResolution {
    let is_reserved = reserved.contains(target);
    let already_exists = if is_dir {
        dir_has_entries(target)
    } else {
        target.exists()
    };
    let conflict = already_exists || is_reserved;
    let same_as_source = !is_dir && paths_equal(target, source);

    match policy {
        ConflictPolicy::Skip => {
            if conflict {
                ConflictResolution::Skip
            } else {
                ConflictResolution::Use(target.to_path_buf())
            }
        }
        ConflictPolicy::Overwrite => {
            if is_reserved {
                ConflictResolution::Use(find_renamed_path(target, is_dir, reserved))
            } else {
                ConflictResolution::Use(target.to_path_buf())
            }
        }
        ConflictPolicy::Rename => {
            if conflict || same_as_source {
                ConflictResolution::Use(find_renamed_path(target, is_dir, reserved))
            } else {
                ConflictResolution::Use(target.to_path_buf())
            }
        }
    }
}

fn find_renamed_path(target: &Path, is_dir: bool, reserved: &HashSet<PathBuf>) -> PathBuf {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let mut counter = 1usize;

    loop {
        let candidate = if is_dir {
            let name = target
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("extracted");
            parent.join(format!("{name}_{counter}"))
        } else {
            let stem = target
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("output");
            let ext = target.extension().and_then(|s| s.to_str()).unwrap_or("");
            if ext.is_empty() {
                parent.join(format!("{stem}_{counter}"))
            } else {
                parent.join(format!("{stem}_{counter}.{ext}"))
            }
        };

        let exists = if is_dir {
            dir_has_entries(&candidate)
        } else {
            candidate.exists()
        };

        if !exists && !reserved.contains(&candidate) {
            return candidate;
        }
        counter += 1;
    }
}

pub fn sanitize_relative_path(raw: &str) -> Option<PathBuf> {
    let normalized = raw.replace('\\', "/");
    let mut clean = PathBuf::new();
    for component in Path::new(&normalized).components() {
        if let Component::Normal(part) = component {
            clean.push(part);
        }
    }
    if clean.as_os_str().is_empty() {
        None
    } else {
        Some(clean)
    }
}

pub fn normalized_rel_key(path: &Path) -> String {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part.to_string_lossy().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub fn unique_output_file(dir: &Path, entry_name: &str, parent_hint: Option<&str>) -> PathBuf {
    let candidate = dir.join(entry_name);
    if !candidate.exists() {
        return candidate;
    }

    let prefix = parent_hint
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("dup");
    let hinted = dir.join(format!("{prefix}_{entry_name}"));
    if !hinted.exists() {
        return hinted;
    }

    let stem = Path::new(entry_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("img");
    let ext = Path::new(entry_name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("bin");
    let mut counter = 1usize;
    loop {
        let next = dir.join(format!("{prefix}_{stem}_{counter}.{ext}"));
        if !next.exists() {
            return next;
        }
        counter += 1;
    }
}

pub fn temp_output_path(output: &Path) -> PathBuf {
    let file_name = output
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("archive");
    let token = uuid::Uuid::new_v4().simple();
    output.with_file_name(format!(".{file_name}.{token}.tmp"))
}

pub fn atomic_replace(tmp_path: &Path, target_path: &Path) -> AppResult<()> {
    if target_path.exists() {
        fs::remove_file(target_path)?;
    }
    fs::rename(tmp_path, target_path)?;
    Ok(())
}

pub fn paths_equal(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_natural_cmp() {
        let mut items = vec!["page10.jpg", "page2.jpg", "Page1.jpg", "page02.jpg", "a.png"];
        items.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(
            items,
            vec!["a.png", "Page1.jpg", "page2.jpg", "page02.jpg", "page10.jpg"]
        );
    }

    #[test]
    fn test_xml_escape() {
        assert_eq!(
            xml_escape(r#"A & B <C> "D" 'E'"#),
            "A &amp; B &lt;C&gt; &quot;D&quot; &apos;E&apos;"
        );
    }

    #[test]
    fn test_build_output_path() {
        let src = Path::new("C:/comics/vol1.cbz");
        let out = build_output_path(src, None, "cbz", true);
        assert_eq!(out, Path::new("C:/comics/vol1.cbz"));

        let out_diff = build_output_path(src, None, "epub", true);
        assert_eq!(out_diff, Path::new("C:/comics/vol1.epub"));

        let folder = Path::new("C:/comics/Volume 1");
        let out_folder = build_output_path(folder, Some(Path::new("C:/out")), "cbz", false);
        assert_eq!(out_folder, Path::new("C:/out/Volume 1.cbz"));
    }

    #[test]
    fn test_resolve_conflict_path() {
        let dir = tempfile::TempDir::new().unwrap();
        let src = dir.path().join("vol1.cbz");
        fs::write(&src, b"dummy").unwrap();
        let reserved = HashSet::new();

        // Rename when target exists / matches source
        match resolve_conflict_path(&src, &src, false, ConflictPolicy::Rename, &reserved) {
            ConflictResolution::Use(p) => assert_eq!(p, dir.path().join("vol1_1.cbz")),
            ConflictResolution::Skip => panic!("expected rename, got skip"),
        }

        // Skip when target exists
        assert!(matches!(
            resolve_conflict_path(&src, &src, false, ConflictPolicy::Skip, &reserved),
            ConflictResolution::Skip
        ));

        // Overwrite keeps original path when not reserved by another active task
        match resolve_conflict_path(&src, &src, false, ConflictPolicy::Overwrite, &reserved) {
            ConflictResolution::Use(p) => assert_eq!(p, src),
            ConflictResolution::Skip => panic!("expected overwrite, got skip"),
        }

        // Overwrite falls back to rename if another active worker already reserved the path
        let mut busy = HashSet::new();
        busy.insert(src.clone());
        match resolve_conflict_path(&src, &src, false, ConflictPolicy::Overwrite, &busy) {
            ConflictResolution::Use(p) => assert_eq!(p, dir.path().join("vol1_1.cbz")),
            ConflictResolution::Skip => panic!("expected rename when reserved, got skip"),
        }
    }
}
