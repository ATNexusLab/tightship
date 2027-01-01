//! Stages the launcher and release before publishing them in the local store.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, FileType},
    io,
    path::Path,
};

use super::super::at;
use crate::install::Error;

pub(super) fn stage_launcher(source: &Path, launcher: &Path) -> Result<(), Error> {
    let folder = staging_parent(launcher)?;
    let staging = tempfile::tempdir_in(folder).map_err(|error| at(folder, error))?;
    let executable = staging.path().join("launcher");
    fs::copy(source, &executable).map_err(|error| at(launcher, error))?;
    fs::rename(executable, launcher).map_err(|error| at(launcher, error))
}

pub(super) fn stage_release(source: &Path, release: &Path) -> Result<(), Error> {
    let source = fs::canonicalize(source).map_err(|error| at(source, error))?;
    let folder = staging_parent(release)?;
    let folder = fs::canonicalize(folder).map_err(|error| at(folder, error))?;
    if folder.starts_with(&source) {
        return Err(at(release, "the release store is inside the source folder"));
    }
    let staging = tempfile::tempdir_in(&folder).map_err(|error| at(&folder, error))?;
    let candidate = staging.path().join("release");
    copy_tree(&source, &candidate).map_err(|error| at(release, error))?;
    fs::rename(candidate, release).map_err(|error| at(release, error))
}

/// Whether two folders hold the same files, by name and content.
pub(super) fn holds_same_files(one: &Path, other: &Path) -> io::Result<bool> {
    let entries = kinds_by_name(one)?;
    if entries != kinds_by_name(other)? {
        return Ok(false);
    }
    for (name, kind) in entries {
        let (one, other) = (one.join(&name), other.join(&name));
        let same = if kind.is_dir() {
            holds_same_files(&one, &other)?
        } else {
            fs::read(one)? == fs::read(other)?
        };
        if !same {
            return Ok(false);
        }
    }
    Ok(true)
}

fn kinds_by_name(folder: &Path) -> io::Result<BTreeMap<OsString, FileType>> {
    fs::read_dir(folder)?
        .map(|entry| entry.and_then(|entry| Ok((entry.file_name(), entry.file_type()?))))
        .collect()
}

fn staging_parent(destination: &Path) -> Result<&Path, Error> {
    let folder = destination
        .parent()
        .ok_or_else(|| at(destination, "the destination has no parent folder"))?;
    fs::create_dir_all(folder).map_err(|error| at(folder, error))?;
    Ok(folder)
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "unsupported entry {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}
