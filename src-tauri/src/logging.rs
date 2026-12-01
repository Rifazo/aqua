//! File logging. Lives in %LOCALAPPDATA%\app.aqua.companion\logs\aqua.log.
//! Only operational events are logged (no message history, no intake data).

use simplelog::{ConfigBuilder, LevelFilter, WriteLogger};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

const MAX_LOG_BYTES: u64 = 1024 * 1024;

pub fn init(dir: &Path) -> Option<PathBuf> {
    if fs::create_dir_all(dir).is_err() {
        return None;
    }
    let path = dir.join("aqua.log");
    // Simple rotation: keep one previous log.
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_LOG_BYTES {
            let _ = fs::rename(&path, dir.join("aqua.old.log"));
        }
    }
    let file = OpenOptions::new().create(true).append(true).open(&path).ok()?;
    let config = ConfigBuilder::new()
        .set_time_format_rfc3339()
        .set_time_offset_to_local()
        .unwrap_or_else(|b| b)
        .add_filter_allow_str("aqua")
        .build();
    let level = if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info };
    WriteLogger::init(level, config, file).ok()?;
    Some(path)
}
