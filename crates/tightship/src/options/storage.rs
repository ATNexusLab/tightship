//! Reads and writes the existing JSON and TOML options formats.

use super::Error;
use crate::system::files::{pretty_json, read_if_present, strip_byte_order_mark};
use serde_json::{Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn read_json(path: &Path) -> Result<Option<Map<String, Value>>, Error> {
    read_table(path, |text| {
        serde_json::from_str(text).map_err(|_| Error::JsonInvalid(path.to_path_buf()))
    })
}

fn read_toml(path: &Path) -> Result<Option<Map<String, Value>>, Error> {
    read_table(path, |text| {
        let table = text
            .parse::<toml::Table>()
            .map_err(|_| Error::TomlInvalid(path.to_path_buf()))?;
        serde_json::to_value(table).map_err(|_| Error::TomlInvalid(path.to_path_buf()))
    })
}

fn read_table(
    path: &Path,
    parse: impl FnOnce(&str) -> Result<Value, Error>,
) -> Result<Option<Map<String, Value>>, Error> {
    let Some(text) =
        read_if_present(path).map_err(|error| Error::Unreadable(path.to_path_buf(), error))?
    else {
        return Ok(None);
    };
    match parse(strip_byte_order_mark(&text))? {
        Value::Object(table) => Ok(Some(table)),
        _ => Err(Error::JsonInvalid(path.to_path_buf())),
    }
}

pub(super) fn write_table(path: &Path, table: &Map<String, Value>) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| Error::Io(error.to_string()))?;
    }
    let text = pretty_json(table).map_err(|error| Error::Io(error.to_string()))?;
    fs::write(path, text).map_err(|error| Error::Io(error.to_string()))?;
    Ok(())
}

/// Selects the stored file and its contents. JSON takes precedence over TOML.
pub(super) fn load(data: Option<&Path>) -> Result<(PathBuf, Map<String, Value>), Error> {
    let Some(data) = data else {
        return Ok((PathBuf::new(), Map::new()));
    };
    let json_file = data.join("options.json");
    if let Some(table) = read_json(&json_file)? {
        return Ok((json_file, table));
    }
    let toml_file = data.join("options.toml");
    let table = read_toml(&toml_file)?.unwrap_or_default();
    Ok((toml_file, table))
}

/// Removes the user-managed JSON file if it exists.
pub(super) fn reset(path: &Path) -> Result<(), Error> {
    if path.is_file() {
        fs::remove_file(path).map_err(|error| Error::Io(error.to_string()))?;
    }
    Ok(())
}
