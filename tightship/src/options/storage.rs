//! Reads and writes the existing JSON and TOML options formats.

use super::Error;
use crate::system::files::{pretty_json, read_if_present, strip_byte_order_mark};
use serde_json::{Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) fn read_table(path: &Path) -> Result<Map<String, Value>, Error> {
    Ok(read_file(path)?.unwrap_or_default())
}

pub(super) fn read_file(path: &Path) -> Result<Option<Map<String, Value>>, Error> {
    let Some(text) =
        read_if_present(path).map_err(|error| Error::Unreadable(path.to_path_buf(), error))?
    else {
        return Ok(None);
    };
    let text = strip_byte_order_mark(&text);
    let value = if path
        .extension()
        .is_some_and(|extension| extension == "toml")
    {
        let invalid = |_| Error::TomlInvalid(path.to_path_buf());
        let table = text.parse::<toml::Table>().map_err(invalid)?;
        serde_json::to_value(table).map_err(|_| Error::TomlInvalid(path.to_path_buf()))?
    } else {
        serde_json::from_str(text).map_err(|_| Error::JsonInvalid(path.to_path_buf()))?
    };
    match value {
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
    if let Some(table) = read_file(&json_file)? {
        return Ok((json_file, table));
    }
    let toml_file = data.join("options.toml");
    let table = read_table(&toml_file)?;
    Ok((toml_file, table))
}

/// Removes the user-managed JSON file if it exists.
pub(super) fn reset(path: &Path) -> Result<(), Error> {
    if path.is_file() {
        fs::remove_file(path).map_err(|error| Error::Io(error.to_string()))?;
    }
    Ok(())
}
