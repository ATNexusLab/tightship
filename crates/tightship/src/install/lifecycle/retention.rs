//! Removes installed releases that sessions and the vault no longer need.

use super::super::{at, store::RELEASES};
use super::{Lifecycle, processes::running_from};
use crate::{install::Error, system::files::remove_folder_if_present, update::Version};
use std::{fs, path::Path};
use sysinfo::System;

pub(super) fn cleanup(
    data: &Path,
    active: &str,
    running_hook: &Path,
    vault: Option<&Path>,
    record: &Lifecycle,
    processes: &System,
) -> Result<(), Error> {
    let store = data.join(RELEASES);
    let entries = fs::read_dir(&store).map_err(|error| at(&store, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| at(&store, error))?;
        let name = entry.file_name();
        let Some(version) = name.to_str() else {
            continue;
        };
        if version == active
            || entry.path() == running_hook
            || record.pending.as_deref() == Some(version)
            || record.activating.is_some()
            || record
                .sessions
                .values()
                .any(|lease| lease.version == version)
            || Version::parse(version).is_none_or(|parsed| parsed.to_string() != version)
            || vault.is_some_and(|vault| {
                fs::canonicalize(entry.path()).is_ok_and(|path| vault.starts_with(path))
            })
            || running_from(processes, &entry.path())
            || !entry
                .file_type()
                .map_err(|error| at(&entry.path(), error))?
                .is_dir()
        {
            continue;
        }
        remove_folder_if_present(&entry.path()).map_err(|error| at(&entry.path(), error))?;
    }
    Ok(())
}
