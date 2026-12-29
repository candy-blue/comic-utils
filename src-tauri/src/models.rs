use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Cbz,
    Zip,
    Pdf,
    Epub,
    #[serde(rename = "7z")]
    SevenZ,
}

impl ArchiveFormat {
    pub fn parse(value: &str) -> AppResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cbz" => Ok(Self::Cbz),
            "zip" => Ok(Self::Zip),
            "pdf" => Ok(Self::Pdf),
            "epub" => Ok(Self::Epub),
            "7z" => Ok(Self::SevenZ),
            other => Err(AppError::UnsupportedFormat(other.to_string())),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Cbz => "cbz",
            Self::Zip => "zip",
            Self::Pdf => "pdf",
            Self::Epub => "epub",
            Self::SevenZ => "7z",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ConflictPolicy {
    #[default]
    Rename,
    Skip,
    Overwrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ExtractMode {
    #[default]
    Preserve,
    Flat,
    Sequential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WindowMaterial {
    #[default]
    Solid,
    Mica,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskOperation {
    Pack,
    Convert,
    Extract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Skipped,
    Failed,
    Cancelled,
}

impl TaskStatus {
    pub fn is_finished(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Skipped | Self::Failed | Self::Cancelled
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: String,
    pub operation: TaskOperation,
    pub source: String,
    pub output: Option<String>,
    #[serde(skip)]
    pub nominal_output: Option<String>,
    pub target_format: Option<String>,
    pub extract_mode: Option<ExtractMode>,
    pub name: String,
    pub status: TaskStatus,
    pub progress: u8,
    pub current: usize,
    pub total: usize,
    pub message: Option<String>,
    pub error: Option<String>,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathMeta {
    pub path: String,
    pub size_bytes: u64,
    pub image_count: usize,
    pub archive_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub language: String,
    pub theme: String,
    pub window_material: WindowMaterial,
    pub pack_format: String,
    pub pack_recursive: bool,
    pub convert_format: String,
    pub concurrent_tasks: usize,
    pub conflict_policy: ConflictPolicy,
    pub extract_mode: ExtractMode,
    pub notify_on_complete: bool,
    pub auto_check_update: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "zh".to_string(),
            theme: "system".to_string(),
            window_material: WindowMaterial::Solid,
            pack_format: "cbz".to_string(),
            pack_recursive: true,
            convert_format: "cbz".to_string(),
            concurrent_tasks: 2,
            conflict_policy: ConflictPolicy::Rename,
            extract_mode: ExtractMode::Preserve,
            notify_on_complete: true,
            auto_check_update: true,
        }
    }
}

impl AppSettings {
    pub fn sanitize(&mut self) {
        if self.language != "zh" && self.language != "en" {
            self.language = "zh".to_string();
        }
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "system".to_string();
        }
        if ArchiveFormat::parse(&self.pack_format).is_err() {
            self.pack_format = "cbz".to_string();
        }
        if ArchiveFormat::parse(&self.convert_format).is_err() {
            self.convert_format = "cbz".to_string();
        }
        self.concurrent_tasks = self.concurrent_tasks.clamp(1, 8);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub release_notes: String,
}

#[derive(Clone, Default)]
pub struct TaskControl {
    cancel: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    condvar: Arc<(Mutex<bool>, Condvar)>,
}

impl TaskControl {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        let (lock, cvar) = &*self.condvar;
        if let Ok(mut guard) = lock.lock() {
            *guard = false;
            self.paused.store(false, Ordering::SeqCst);
            cvar.notify_all();
        }
    }

    pub fn pause(&self) {
        if self.is_cancelled() {
            return;
        }
        self.paused.store(true, Ordering::SeqCst);
        let (lock, _) = &*self.condvar;
        if let Ok(mut guard) = lock.lock() {
            *guard = true;
        }
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        let (lock, cvar) = &*self.condvar;
        if let Ok(mut guard) = lock.lock() {
            *guard = false;
            cvar.notify_all();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn check_pause_or_cancel(&self) -> AppResult<()> {
        if self.is_cancelled() {
            return Err(AppError::Cancelled);
        }
        if self.is_paused() {
            let (lock, cvar) = &*self.condvar;
            let mut guard = lock
                .lock()
                .map_err(|_| AppError::Other("Task control lock poisoned".to_string()))?;
            while *guard && !self.is_cancelled() {
                guard = cvar
                    .wait(guard)
                    .map_err(|_| AppError::Other("Task control wait poisoned".to_string()))?;
            }
        }
        if self.is_cancelled() {
            return Err(AppError::Cancelled);
        }
        Ok(())
    }
}
