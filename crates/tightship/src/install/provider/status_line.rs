//! Applies and restores native terminal displays in the user's configuration.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use toml_edit::{Array, DocumentMut, TableLike, Value as TomlValue};

use super::super::configuration::write_json;
use super::super::{at, metadata::Installation, problem};
use crate::install::Error;
use crate::system::files::{read_if_present, remove_file_if_present};

const RECORD: &str = "status-line.json";

#[derive(Deserialize, Serialize)]
struct Preset {
    status_line: Vec<String>,
    terminal_title: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Previous {
    applied: bool,
    had_tui: bool,
    status_line: Option<Vec<String>>,
    terminal_title: Option<Vec<String>>,
    preset: Preset,
}

/// Applies the preset or restores the user's lists under the installation lifecycle lock.
///
/// # Errors
///
/// When the restoration record or user configuration is invalid or cannot be written.
pub(in crate::install) fn sync(
    install: &Installation,
    enabled_release: Option<&Path>,
) -> Result<(), Error> {
    let record = install.data.join(RECORD);
    let saved: Option<Previous> = read_if_present(&record)
        .map_err(|error| at(&record, error))?
        .map(|text| serde_json::from_str(&text).map_err(|error| at(&record, error)))
        .transpose()?;
    match (&saved, enabled_release.is_some()) {
        (None, false) | (Some(Previous { applied: true, .. }), true) => return Ok(()),
        _ => {}
    }

    let file = config_path(install)?;
    let original = read_if_present(&file).map_err(|error| at(&file, error))?;
    let text = original.as_deref().unwrap_or_default();
    let body = crate::system::files::strip_byte_order_mark(text);
    let mut config = body
        .parse::<DocumentMut>()
        .map_err(|error| at(&file, error))?;
    let tui = config.get("tui");
    let table = tui.and_then(toml_edit::Item::as_table_like);
    if tui.is_some() && table.is_none() {
        return Err(at(&file, "expected a tui table"));
    }
    let footer = list(table, "status_line", &file)?;
    let title = list(table, "terminal_title", &file)?;

    let Some(release) = enabled_release else {
        let previous = saved.expect("disable requires a restoration record");
        if let Some(table) = config
            .get_mut("tui")
            .and_then(toml_edit::Item::as_table_like_mut)
        {
            if footer.as_ref() == Some(&previous.preset.status_line) {
                set(table, "status_line", previous.status_line.as_deref());
            }
            if title.as_ref() == Some(&previous.preset.terminal_title) {
                set(table, "terminal_title", previous.terminal_title.as_deref());
            }
            if !previous.had_tui && table.is_empty() {
                config.remove("tui");
            }
        }
        return commit_config(&file, original.as_deref(), &config, || {
            remove_file_if_present(&record).map_err(|error| at(&record, error))
        });
    };

    let mut previous = match saved {
        Some(previous) => previous,
        None => {
            let preset_file = release.join("terminal-displays.toml");
            let source =
                fs::read_to_string(&preset_file).map_err(|error| at(&preset_file, error))?;
            let preset = toml::from_str(&source).map_err(|error| at(&preset_file, error))?;
            let previous = Previous {
                applied: false,
                had_tui: tui.is_some(),
                status_line: footer.clone(),
                terminal_title: title.clone(),
                preset,
            };
            // Either list can be restored even if the process stops just after the config write.
            write_record(&record, &previous)?;
            previous
        }
    };
    let tui = config
        .entry("tui")
        .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()))
        .as_table_like_mut()
        .expect("tui is a table");
    if footer == previous.status_line && footer.as_ref() != Some(&previous.preset.status_line) {
        set(tui, "status_line", Some(&previous.preset.status_line));
    }
    if title == previous.terminal_title && title.as_ref() != Some(&previous.preset.terminal_title) {
        set(tui, "terminal_title", Some(&previous.preset.terminal_title));
    }
    previous.applied = true;
    commit_config(&file, original.as_deref(), &config, || {
        write_record(&record, &previous)
    })
}

fn config_path(install: &Installation) -> Result<PathBuf, Error> {
    let file = install.home.join("config.toml");
    match fs::symlink_metadata(&file) {
        Ok(entry) if entry.is_symlink() => {
            fs::canonicalize(&file).map_err(|error| at(&file, error))
        }
        Ok(_) => Ok(file),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(file),
        Err(error) => Err(at(&file, error)),
    }
}

fn list(
    table: Option<&dyn TableLike>,
    key: &str,
    file: &Path,
) -> Result<Option<Vec<String>>, Error> {
    let Some(item) = table.and_then(|table| table.get(key)) else {
        return Ok(None);
    };
    item.as_array()
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect()
        })
        .map(Some)
        .ok_or_else(|| at(file, format!("expected tui.{key} to be a list of strings")))
}

fn set(table: &mut dyn TableLike, key: &str, value: Option<&[String]>) {
    if let Some(value) = value {
        let array = value.iter().map(String::as_str).collect::<Array>();
        table.insert(key, toml_edit::Item::Value(TomlValue::Array(array)));
    } else {
        table.remove(key);
    }
}

fn commit_config(
    file: &Path,
    original: Option<&str>,
    config: &DocumentMut,
    finish: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Error> {
    let text = original.unwrap_or_default();
    let body = crate::system::files::strip_byte_order_mark(text);
    let updated = config.to_string();
    if updated == body {
        return finish();
    }
    let bom = &text[..text.len() - body.len()];
    write_config(file, &format!("{bom}{updated}"))?;
    if let Err(error) = finish() {
        let rollback = match original {
            Some(text) => write_config(file, text),
            None => remove_file_if_present(file).map_err(|error| at(file, error)),
        };
        return match rollback {
            Ok(()) => Err(error),
            Err(rollback) => Err(problem(format!("{error}; rollback: {rollback}"))),
        };
    }
    Ok(())
}

fn write_config(file: &Path, text: &str) -> Result<(), Error> {
    let parent = file.parent().expect("the configuration has a parent");
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|error| at(file, error))?;
    if let Ok(existing) = fs::metadata(file) {
        temporary
            .as_file()
            .set_permissions(existing.permissions())
            .map_err(|error| at(file, error))?;
    }
    temporary
        .write_all(text.as_bytes())
        .map_err(|error| at(file, error))?;
    temporary.persist(file).map_err(|error| at(file, error))?;
    Ok(())
}

fn write_record(file: &Path, previous: &Previous) -> Result<(), Error> {
    let value = serde_json::to_value(previous).map_err(|error| at(file, error))?;
    write_json(file, &value)
}
