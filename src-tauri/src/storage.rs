//! Crash-safe JSON storage.
//!
//! Writes go to a temp file first and are then renamed over the target, so a
//! power cut can never leave a half-written file. The previous good version is
//! kept as `<name>.bak`. A file that fails to parse is moved aside as
//! `<name>.corrupt-<timestamp>` and the backup (or defaults) is used instead.

use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        if let Err(e) = fs::create_dir_all(&dir) {
            log::error!("cannot create data dir {}: {e}", dir.display());
        }
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Read raw JSON, falling back to the backup when the main file is damaged.
    pub fn load_value(&self, name: &str) -> Option<serde_json::Value> {
        let main = self.path(name);
        let bak = self.path(&format!("{name}.bak"));
        match read_json(&main) {
            Ok(Some(v)) => return Some(v),
            Ok(None) => {}
            Err(e) => {
                log::warn!("{name} is unreadable ({e}); moving it aside");
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let _ = fs::rename(&main, self.path(&format!("{name}.corrupt-{stamp}")));
            }
        }
        match read_json(&bak) {
            Ok(Some(v)) => {
                log::info!("restored {name} from backup");
                Some(v)
            }
            _ => None,
        }
    }

    pub fn load<T: DeserializeOwned + Default>(&self, name: &str) -> T {
        match self.load_value(name) {
            Some(v) => serde_json::from_value(v).unwrap_or_else(|e| {
                log::warn!("{name} has an unexpected shape ({e}); using defaults");
                T::default()
            }),
            None => T::default(),
        }
    }

    pub fn save<T: Serialize>(&self, name: &str, value: &T) {
        if let Err(e) = self.try_save(name, value) {
            log::error!("failed to save {name}: {e}");
        }
    }

    fn try_save<T: Serialize>(&self, name: &str, value: &T) -> std::io::Result<()> {
        let main = self.path(name);
        let tmp = self.path(&format!("{name}.tmp"));
        let bak = self.path(&format!("{name}.bak"));
        let data = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
        fs::write(&tmp, &data)?;
        if main.exists() {
            let _ = fs::copy(&main, &bak);
        }
        fs::rename(&tmp, &main)
    }

}

fn read_json(path: &Path) -> Result<Option<serde_json::Value>, String> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return Err("empty file".into());
    }
    serde_json::from_str(text).map(Some).map_err(|e| e.to_string())
}
