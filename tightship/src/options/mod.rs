//! The plugin's options: read from the environment, then `options.json` or `options.toml`, and set by the user.

mod storage;

use std::env;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use self::storage::{read_json, write_table};
use crate::system::env::{expand_tilde, optional_variable};
use crate::system::files::pretty_json;

const OPTION_NAMES: &[&str] = &[
    "contract",
    "memory",
    "status_line",
    "auto_update",
    "subscription_billing",
    "vault_folder",
];

fn options_json() -> Result<PathBuf, Error> {
    Ok(crate::system::env::variable("TIGHTSHIP_DATA")?.join("options.json"))
}

/// Whether an on/off option is off, for `tightship options disabled`.
///
/// # Errors
///
/// When the name is unknown or names the vault folder, or the options are invalid.
pub(crate) fn disabled(name: &str) -> Result<bool, Error> {
    validate_name(name)?;
    if name == "vault_folder" {
        return Err(Error::FolderIsNotBoolean);
    }
    Ok(!load()?.is_enabled(name)?)
}

fn validate_name(name: &str) -> Result<(), Error> {
    if OPTION_NAMES.contains(&name) {
        Ok(())
    } else {
        Err(Error::Unknown(name.to_owned()))
    }
}

/// Stores an option's value in `options.json`.
///
/// # Errors
///
/// When the name is unknown, an on/off value is not `true` or `false`, or the file cannot be read or written.
pub(crate) fn set(name: &str, value: &str) -> Result<String, Error> {
    validate_name(name)?;
    let path = options_json()?;
    let mut table = read_json(&path)?.unwrap_or_default();
    let display = if name == "vault_folder" {
        let expanded = expand_tilde(Path::new(value.trim()));
        let stored = expanded.to_string_lossy().into_owned();
        table.insert(name.to_owned(), Value::String(stored.clone()));
        stored
    } else {
        let enabled = parse_boolean_value(name, value)?;
        table.insert(name.to_owned(), Value::Bool(enabled));
        enabled.to_string()
    };
    write_table(&path, &table)?;
    Ok(display)
}

/// Formats the options stored in `options.json`.
///
/// # Errors
///
/// When the file cannot be read or is invalid.
pub(crate) fn list() -> Result<String, Error> {
    let table = read_json(&options_json()?)?.unwrap_or_default();
    pretty_json(&table).map_err(|error| Error::Io(error.to_string()))
}

/// Removes `options.json`, so every option goes back to its default.
///
/// # Errors
///
/// When the file exists and cannot be removed.
pub(crate) fn reset() -> Result<PathBuf, Error> {
    let path = options_json()?;
    storage::reset(&path)?;
    Ok(path)
}

fn parse_boolean_value(name: &str, value: &str) -> Result<bool, Error> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(Error::NotBoolean(name.to_owned())),
    }
}

/// The options a command runs with.
pub(crate) struct Options {
    pub contract: bool,
    pub memory: bool,
    pub status_line: bool,
    pub auto_update: bool,
    pub vault_folder: Option<PathBuf>,
    file: PathBuf,
    table: Map<String, Value>,
}

impl Options {
    /// Returns a resolved boolean or looks up an additional option by name.
    ///
    /// # Errors
    ///
    /// When an additional option has a non-boolean value in the file and no environment override.
    pub(crate) fn is_enabled(&self, name: &str) -> Result<bool, Error> {
        let value = match name {
            "contract" => self.contract,
            "memory" => self.memory,
            "status_line" => self.status_line,
            "auto_update" => self.auto_update,
            _ => return resolve_boolean(&self.file, &self.table, name),
        };
        Ok(value)
    }
}

fn resolve_boolean(file: &Path, table: &Map<String, Value>, name: &str) -> Result<bool, Error> {
    let variable = format!("TIGHTSHIP_{}", name.to_ascii_uppercase().replace('-', "_"));
    if let Some(value) = env::var_os(variable).filter(|value| !value.is_empty()) {
        return Ok(value != "false");
    }
    match table.get(name) {
        None => Ok(true),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(Error::FileValueInvalid(file.to_path_buf(), name.to_owned())),
    }
}

/// Reads the options, with the environment over the file and the file over the defaults.
///
/// # Errors
///
/// When the options file cannot be read or holds an invalid value.
pub(crate) fn load() -> Result<Options, Error> {
    load_at(optional_variable("TIGHTSHIP_DATA").as_deref())
}

/// Reads options from the specified data directory with environment overrides.
///
/// # Errors
///
/// When the options file cannot be read or contains an invalid value.
pub(crate) fn load_at(data: Option<&Path>) -> Result<Options, Error> {
    let (file, table) = storage::load(data)?;

    let file_vault_folder = match table.get("vault_folder") {
        None => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(expand_tilde(Path::new(value.trim()))),
        Some(_) => {
            return Err(Error::FileValueInvalid(file, "vault_folder".to_owned()));
        }
    };
    let vault_folder = optional_variable("TIGHTSHIP_VAULT")
        .map(|value| expand_tilde(&value))
        .or(file_vault_folder);

    Ok(Options {
        contract: resolve_boolean(&file, &table, "contract")?,
        memory: resolve_boolean(&file, &table, "memory")?,
        status_line: resolve_boolean(&file, &table, "status_line")?,
        auto_update: resolve_boolean(&file, &table, "auto_update")?,
        vault_folder,
        file,
        table,
    })
}

/// A failure reported by the options module.
#[derive(Debug)]
pub(crate) enum Error {
    Unknown(String),
    Unreadable(PathBuf, io::Error),
    TomlInvalid(PathBuf),
    JsonInvalid(PathBuf),
    FileValueInvalid(PathBuf, String),
    NotBoolean(String),
    Io(String),
    FolderIsNotBoolean,
    Environment(crate::system::env::MissingVariable),
}

impl std::fmt::Display for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(name) => {
                write!(formatter, "unknown option \"{name}\"")
            }
            Self::Unreadable(path, error) => {
                write!(formatter, "cannot read {}: {error}", path.display())
            }
            Self::TomlInvalid(path) => {
                write!(formatter, "{} is not valid TOML", path.display())
            }
            Self::JsonInvalid(path) => {
                write!(formatter, "{} is not valid JSON", path.display())
            }
            Self::FileValueInvalid(path, name) => write!(
                formatter,
                "{} has an invalid value for {name}",
                path.display()
            ),
            Self::NotBoolean(name) => {
                write!(formatter, "{name} must be true or false")
            }
            Self::Io(message) => write!(formatter, "{message}"),
            Self::FolderIsNotBoolean => {
                write!(formatter, "vault_folder is a folder, not an on/off option")
            }
            Self::Environment(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for Error {}

impl From<crate::system::env::MissingVariable> for Error {
    fn from(error: crate::system::env::MissingVariable) -> Self {
        Self::Environment(error)
    }
}
