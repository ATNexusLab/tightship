//! Prepares the installed session handlers and recognizes handlers the plugin owns.

use std::{fs, path::Path};

use serde_json::{Value, json};

use super::super::at;
use crate::install::Error;

pub(in crate::install) fn hook_command(launcher: &Path) -> Result<String, Error> {
    let path = launcher
        .to_str()
        .ok_or_else(|| at(launcher, "path is not UTF-8"))?;
    #[cfg(windows)]
    let command = {
        if path.contains(['%', '"', '\r', '\n']) {
            return Err(at(launcher, "path cannot be quoted for the session hook"));
        }
        format!("\"{path}\" hook dispatch-installed")
    };
    #[cfg(not(windows))]
    let command = format!("'{}' hook dispatch-installed", path.replace('\'', "'\\''"));
    Ok(command)
}

pub(in crate::install) fn owns_handler(handler: &Value, command: &str, launcher: &Path) -> bool {
    let Some(existing) = handler["command"]
        .as_str()
        .filter(|_| handler["type"] == "command")
    else {
        return false;
    };
    if existing == command {
        return true;
    }
    let Some(quoted) = existing.strip_suffix(" hook dispatch-installed") else {
        return false;
    };
    #[cfg(windows)]
    let unquoted = quoted
        .strip_prefix('"')
        .and_then(|path| path.strip_suffix('"'))
        .map(str::to_owned);
    #[cfg(not(windows))]
    let unquoted = quoted
        .strip_prefix('\'')
        .and_then(|path| path.strip_suffix('\''))
        .map(|path| path.replace("'\\''", "'"));
    let Some(path) = unquoted.filter(|path| Path::new(path).is_absolute()) else {
        return false;
    };
    fs::canonicalize(launcher)
        .is_ok_and(|expected| fs::canonicalize(path).is_ok_and(|path| path == expected))
}

pub(in crate::install) fn prepare_hook(
    document: &mut Value,
    event: &str,
    group: &mut Value,
    (command, launcher): (&str, &Path),
    file: &Path,
) -> Result<(), Error> {
    group["hooks"][0]["command"] = json!(command);
    let root = document
        .as_object_mut()
        .ok_or_else(|| at(file, "expected a JSON object"))?;
    let events = root
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| at(file, "expected a hooks object"))?;
    let groups = events
        .entry(event)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| at(file, format!("expected a {event} array")))?;
    if let Some(handler) = groups
        .iter_mut()
        .filter_map(|group| group["hooks"].as_array_mut())
        .flatten()
        .find(|hook| owns_handler(hook, command, launcher))
    {
        if let Some(limit) = group["hooks"][0].get("additionalContextLimit") {
            handler["additionalContextLimit"] = limit.clone();
        }
        return Ok(());
    }
    groups.push(group.clone());
    Ok(())
}
