//! The rate limits a session last reported, cached so a session that reports none still shows them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{Map, Value};

use crate::system::env::optional_variable;

const CACHE: &str = "rate-limits.json";
const WINDOWS: [&str; 2] = ["five_hour", "seven_day"];

pub(super) struct Reading {
    pub(super) percentage: f64,
    pub(super) resets_at: Option<i64>,
}

pub(super) struct Windows {
    pub(super) five_hour: Option<Reading>,
    pub(super) seven_day: Option<Reading>,
}

/// Resolves the reported and cached windows without changing the harness payload.
pub(super) fn readings(reported: Option<&Value>) -> Windows {
    let cache_path = optional_variable("TIGHTSHIP_DATA")
        .filter(|folder| folder.is_dir())
        .map(|folder| folder.join(CACHE));
    let cached: Map<String, Value> = cache_path
        .as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let mut available = Map::new();
    let now = Timestamp::now().as_second();
    for window in WINDOWS {
        let fresh = reported
            .and_then(|limits| limits.get(window))
            .filter(|reading| reading.is_object());
        let reading = fresh.or_else(|| {
            if reported.is_some_and(|limits| !limits.is_object()) {
                return None;
            }
            cached.get(window).filter(|reading| current(reading, now))
        });
        if let Some(reading) = reading {
            available.insert(window.to_owned(), reading.clone());
        }
    }
    if let Some(path) = cache_path
        && available != cached
    {
        // A failed cache write must not break the status line.
        let _ = write_cache(&path, &available);
    }
    let reading = |window| {
        let value = available.get(window)?;
        Some(Reading {
            percentage: value.get("used_percentage")?.as_f64()?,
            resets_at: value.get("resets_at").and_then(Value::as_i64),
        })
    };
    Windows {
        five_hour: reading("five_hour"),
        seven_day: reading("seven_day"),
    }
}

fn current(reading: &Value, now: i64) -> bool {
    reading
        .get("resets_at")
        .and_then(Value::as_i64)
        .is_some_and(|reset| reset > now)
        && reading.get("used_percentage").is_some_and(Value::is_number)
}

fn write_cache(file: &Path, remembered: &Map<String, Value>) -> io::Result<()> {
    let text = serde_json::to_string(remembered).map_err(io::Error::other)?;
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let written = fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, file));
    if written.is_err() {
        // The write already failed; that error is the one returned.
        let _ = fs::remove_file(&temporary);
    }
    written
}
