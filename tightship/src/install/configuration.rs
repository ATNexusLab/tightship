//! Reads, writes, and restores local installation configuration.

use std::{fs, path::Path};

use serde_json::{Value, json};

use super::at;
use crate::install::Error;
use crate::system::files::{read_if_present, remove_file_if_present, strip_byte_order_mark};

pub(super) fn read_json(file: &Path) -> Result<Value, Error> {
    let text = read_if_present(file).map_err(|error| at(file, error))?;
    parse_json(file, text.as_deref())
}

pub(super) fn parse_json(file: &Path, text: Option<&str>) -> Result<Value, Error> {
    text.map_or_else(
        || Ok(json!({})),
        |text| serde_json::from_str(strip_byte_order_mark(text)).map_err(|error| at(file, error)),
    )
}

pub(super) fn write_json(file: &Path, value: &Value) -> Result<(), Error> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| at(file, error))?;
    bytes.push(b'\n');
    write_atomic(file, &bytes)
}

pub(super) fn write_atomic(file: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| at(file, error))?;
    }
    let staging = file.with_extension("tightship.tmp");
    fs::write(&staging, bytes).map_err(|error| at(&staging, error))?;
    fs::rename(&staging, file).map_err(|error| at(file, error))
}

pub(super) fn restore(file: &Path, before: Option<&str>) -> Result<(), Error> {
    match before {
        Some(backup) => write_atomic(file, backup.as_bytes()),
        None => remove_file_if_present(file).map_err(|error| at(file, error)),
    }
}
