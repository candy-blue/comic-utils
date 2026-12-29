use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

use crate::error::AppResult;
use crate::models::AppSettings;

pub struct ConfigService {
    path: PathBuf,
    settings: RwLock<AppSettings>,
}

impl ConfigService {
    pub fn load() -> Self {
        let base_dir = dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("ComicUtils");
        let path = base_dir.join("settings.json");

        let mut settings = if let Ok(raw) = fs::read_to_string(&path) {
            serde_json::from_str::<AppSettings>(&raw).unwrap_or_default()
        } else {
            AppSettings::default()
        };
        settings.sanitize();

        Self {
            path,
            settings: RwLock::new(settings),
        }
    }

    pub fn get(&self) -> AppSettings {
        self.settings
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn update(&self, mut next: AppSettings) -> AppResult<AppSettings> {
        next.sanitize();
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(&next)
            .map_err(|e| crate::error::AppError::Other(format!("Serialize settings failed: {e}")))?;

        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        if self.path.exists() {
            let _ = fs::remove_file(&self.path);
        }
        fs::rename(&tmp, &self.path)?;

        if let Ok(mut guard) = self.settings.write() {
            *guard = next.clone();
        }
        Ok(next)
    }
}
