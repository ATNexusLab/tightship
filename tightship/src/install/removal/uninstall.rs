//! Removes the plugin's native registrations, hook handlers, and owned files.

use std::{
    env, fs, io,
    path::{self, Path},
};

use serde_json::{Value, json};

use super::super::configuration::{read_json, write_json};
use super::super::provider::hooks::{hook_command, owns_handler};
use super::super::{
    at, lifecycle,
    metadata::Installation,
    provider::status_line,
    store::{ACTIVE, LAUNCHER, RELEASES, release_root},
};
use crate::install::Error;
use crate::system::files::{remove_file_if_present, remove_folder_if_present};
use crate::update::state;

const REMOVAL: &str = "uninstall.json";

/// Removes an installation from a binary outside the installed release and cache directories.
///
/// # Errors
///
/// When the installation is in use, ownership cannot be verified, or a removal step fails.
pub(crate) fn uninstall(home: &Path) -> Result<(), Error> {
    let home = path::absolute(home).map_err(|error| at(home, error))?;
    let data = home.join("tightship");
    let receipt = data.join(REMOVAL);
    if fs::symlink_metadata(&data).is_ok_and(|entry| entry.is_symlink()) {
        return Err(at(&data, "installation directory is a symbolic link"));
    }
    if !receipt.is_file() && !data.join(ACTIVE).is_file() {
        return Ok(());
    }
    let executable = env::current_exe().map_err(|error| at(&data, error))?;
    ensure_external(&executable, &data)?;
    let update_guard = state::lock_existing(&data)?
        .ok_or_else(|| at(&data, "another Tightship installation or update is running"))?;
    let lifecycle_guard = lifecycle::lock(&data)?;

    let saved = load_receipt(&receipt, &data)?;
    let install = Installation::from_input(&saved["installation"], &receipt, &home)?;
    let registered = install.owns_registration()?;
    ensure_external(&executable, &install.cache_root())?;
    lifecycle::check_idle(&install)?;
    write_json(&receipt, &saved)?;

    status_line::sync(&install, None)?;
    remove_registration(&install, registered)?;
    remove_handlers(&install.hooks_file, &data.join(LAUNCHER))?;
    remove_marketplace_file(&install)?;
    let vault = saved["vault"].as_str().map(Path::new);
    let canonical_data = fs::canonicalize(&data).map_err(|error| at(&data, error))?;
    remove_contents(&canonical_data, vault, &canonical_data)?;

    drop(lifecycle_guard);
    let lifecycle_lock = data.join("lifecycle.lock");
    remove_file_if_present(&lifecycle_lock).map_err(|error| at(&lifecycle_lock, error))?;
    remove_file_if_present(&receipt).map_err(|error| at(&receipt, error))?;
    drop(update_guard);
    remove_empty(&data)
}

fn ensure_external(executable: &Path, root: &Path) -> Result<(), Error> {
    if fs::canonicalize(root).is_ok_and(|root| executable.starts_with(root)) {
        return Err(at(
            executable,
            "run uninstall-local from outside the installation",
        ));
    }
    Ok(())
}

fn load_receipt(receipt: &Path, data: &Path) -> Result<Value, Error> {
    if receipt.is_file() {
        return read_json(receipt);
    }
    let active = data.join(ACTIVE);
    let version = fs::read_to_string(&active).map_err(|error| at(&active, error))?;
    let release = release_root(data, &version)?;
    let metadata = read_json(&release.join("local-install.json"))?;
    let vault = crate::options::load_at(Some(data))?
        .vault_folder
        .map(|path| fs::canonicalize(&path).or_else(|_| path::absolute(path)))
        .transpose()
        .map_err(|error| at(data, error))?;
    Ok(json!({ "installation": metadata, "vault": vault }))
}

fn remove_registration(install: &Installation, registered: bool) -> Result<(), Error> {
    let config = install.config()?;
    if registered
        || install.cache_root().exists()
        || config
            .get("plugins")
            .and_then(|plugins| plugins.get(&install.selector))
            .is_some()
    {
        install.command(&["plugin", "remove", &install.selector])?;
    }
    if registered {
        install.command(&["plugin", "marketplace", "remove", &install.name])?;
    }
    Ok(())
}

fn remove_marketplace_file(install: &Installation) -> Result<(), Error> {
    remove_file_if_present(&install.marketplace_file)
        .map_err(|error| at(&install.marketplace_file, error))?;
    for directory in install
        .marketplace_file
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
    {
        if directory == install.data {
            break;
        }
        remove_empty(directory)?;
    }

    Ok(())
}

fn remove_empty(folder: &Path) -> Result<(), Error> {
    match fs::remove_dir(folder) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(at(folder, error)),
    }
}

fn remove_handlers(file: &Path, launcher: &Path) -> Result<(), Error> {
    let command = hook_command(launcher)?;
    let mut document = read_json(file)?;
    let Some(events) = document.get_mut("hooks").and_then(Value::as_object_mut) else {
        return Ok(());
    };
    let mut changed = false;
    for event in ["SessionStart", "SessionEnd"] {
        if let Some(groups) = events.get_mut(event).and_then(Value::as_array_mut) {
            let mut removed_event = false;
            groups.retain_mut(|group| {
                let Some(handlers) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                    return true;
                };
                let before = handlers.len();
                handlers.retain(|handler| !owns_handler(handler, &command, launcher));
                let removed = handlers.len() != before;
                removed_event |= removed;
                !removed || !handlers.is_empty()
            });
            changed |= removed_event;
            if removed_event && groups.is_empty() {
                events.remove(event);
            }
        }
    }
    if !changed {
        return Ok(());
    }
    if events.is_empty() {
        document
            .as_object_mut()
            .expect("hooks document is an object")
            .remove("hooks");
    }
    if document.as_object().is_some_and(serde_json::Map::is_empty) {
        remove_file_if_present(file).map_err(|error| at(file, error))
    } else {
        write_json(file, &document)
    }
}

fn remove_contents(folder: &Path, vault: Option<&Path>, root: &Path) -> Result<(), Error> {
    let nested_vault = vault.filter(|vault| *vault != root && vault.starts_with(root));
    for entry in fs::read_dir(folder).map_err(|error| at(folder, error))? {
        let entry = entry.map_err(|error| at(folder, error))?;
        let path = entry.path();
        if folder == root
            && !matches!(
                entry.file_name().to_str(),
                Some(
                    ACTIVE
                        | RELEASES
                        | LAUNCHER
                        | "options.json"
                        | "options.toml"
                        | "lifecycle.json"
                        | "update"
                        | "update.json"
                )
            )
        {
            continue;
        }
        if nested_vault.is_some_and(|vault| path.starts_with(vault)) {
            continue;
        }
        let kind = entry.file_type().map_err(|error| at(&path, error))?;
        if kind.is_dir() && nested_vault.is_some_and(|vault| vault.starts_with(&path)) {
            remove_contents(&path, nested_vault, root)?;
        } else if kind.is_dir() {
            remove_folder_if_present(&path).map_err(|error| at(&path, error))?;
        } else {
            remove_file_if_present(&path).map_err(|error| at(&path, error))?;
        }
    }
    Ok(())
}
