//! Stages the launcher and release before publishing them in the local store.

use std::{fs, io, path::Path};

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
