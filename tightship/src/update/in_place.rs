//! Putting an extracted release in place of the plugin's files, and back on failure.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::update::Error;

use super::release::Candidate;

/// The folder under the plugin's root the release is extracted into.
pub(super) const STAGING: &str = ".update";
const ASIDE: &str = ".tightship-old";

/// Keeps `hooks.windows.json` as `hooks.json` on Windows, and drops it elsewhere.
///
/// # Errors
///
/// When the file cannot be renamed or removed.
fn place_windows_hooks(staging: &Path) -> Result<(), Error> {
    let windows_hooks = staging.join("hooks.windows.json");
    if !windows_hooks.is_file() {
        return Ok(());
    }
    let placed = if cfg!(windows) {
        fs::rename(&windows_hooks, staging.join("hooks.json"))
    } else {
        fs::remove_file(&windows_hooks)
    };
    placed.map_err(|error| Error::ApplyFailed(windows_hooks, error))
}

/// Moves the plugin's files aside and the release's into place, moving them back when one move fails.
///
/// # Errors
///
/// When a file cannot be moved; the files already moved are put back first.
fn swap(root: &Path, staging: &Path) -> Result<(), Error> {
    remove_aside_and_empty(root);
    let mut incoming = Vec::new();
    collect_files(staging, staging, &mut incoming)?;
    let incoming_paths: HashSet<&Path> = incoming.iter().map(PathBuf::as_path).collect();
    let mut outgoing = Vec::new();
    collect_files(root, root, &mut outgoing)?;
    outgoing.retain(|file| !in_dot_folder(file) || incoming_paths.contains(file.as_path()));
    let mut renamed: Vec<(PathBuf, PathBuf)> = Vec::new();
    let moves = outgoing
        .iter()
        .map(|file| (root.join(file), aside(&root.join(file))))
        .chain(
            incoming
                .iter()
                .map(|file| (staging.join(file), root.join(file))),
        );
    for (from, to) in moves {
        let moved = match to.parent() {
            Some(parent) => fs::create_dir_all(parent),
            None => Ok(()),
        }
        .and_then(|()| fs::rename(&from, &to));
        if let Err(error) = moved {
            for (from, to) in renamed.iter().rev() {
                // The failed move is the error reported; a rollback error would only hide it.
                let _ = fs::rename(to, from);
            }
            return Err(Error::ApplyFailed(to, error));
        }
        renamed.push((from, to));
    }
    clean(root);
    Ok(())
}

fn clean(root: &Path) {
    // Leftovers of a finished swap are cleared at the next update.
    let _ = fs::remove_dir_all(root.join(STAGING));
    remove_aside_and_empty(root);
}

fn remove_aside_and_empty(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && entry.file_name() != ".git" {
            remove_aside_and_empty(&path);
            let _ = fs::remove_dir(&path);
        } else if kind.is_file() && entry.file_name().to_string_lossy().ends_with(ASIDE) {
            // An aside file left behind is cleared at the next update.
            let _ = fs::remove_file(&path);
        }
    }
}

fn collect_files(folder: &Path, root: &Path, found: &mut Vec<PathBuf>) -> Result<(), Error> {
    let unreadable = |error| Error::ApplyFailed(folder.to_path_buf(), error);
    for entry in fs::read_dir(folder).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let path = entry.path();
        let relative = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        let kind = entry.file_type().map_err(unreadable)?;
        if relative == Path::new(STAGING) || relative == Path::new(".git") {
            continue;
        }
        if kind.is_dir() {
            collect_files(&path, root, found)?;
        } else if !entry.file_name().to_string_lossy().ends_with(ASIDE) {
            found.push(relative);
        }
    }
    Ok(())
}

fn in_dot_folder(file: &Path) -> bool {
    let mut components = file.components();
    let first = components.next();
    components.next().is_some()
        && first.is_some_and(|first| first.as_os_str().to_string_lossy().starts_with('.'))
}

fn aside(file: &Path) -> PathBuf {
    let mut name = OsString::from(file.as_os_str());
    name.push(ASIDE);
    PathBuf::from(name)
}

pub(super) fn install(root: &Path, staging: &Path, candidate: &Candidate) -> Result<(), Error> {
    let applied = candidate
        .extract(staging)
        .and_then(|()| place_windows_hooks(staging))
        .and_then(|()| swap(root, staging));
    // A cleanup failure must not hide the original install result.
    let _ = fs::remove_dir_all(staging);
    applied
}
