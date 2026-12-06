//! Which vault scope a project belongs to, from the name of its repository's folder.

use std::env;
use std::fs;
use std::io;
use std::path::Path;

use crate::failure::Failure;

/// The scope of the working folder.
///
/// # Errors
///
/// When the vault's `notes/` folder cannot be read.
pub(crate) fn scope(vault: &Path) -> Result<String, Failure> {
    scope_of(
        vault,
        &env::current_dir().expect("the command's working directory"),
    )
}

/// The scope of the folder: a scope folder that matches its repository's name, or one that prefixes it.
///
/// # Errors
///
/// When the vault's `notes/` folder cannot be read.
pub(crate) fn scope_of(vault: &Path, folder: &Path) -> Result<String, Failure> {
    let top = repository_root(folder).unwrap_or(folder);
    let name = normalize(&top.file_name().unwrap_or_default().to_string_lossy());
    let scopes = scope_folders(vault)?;
    if scopes.contains(&name) {
        return Ok(name);
    }
    let prefix = scopes
        .into_iter()
        .filter(|scope| scope != "all")
        .filter(|scope| {
            name.strip_prefix(scope.as_str())
                .is_some_and(|rest| rest.starts_with(['-', '_']))
        })
        .max_by_key(String::len);
    Ok(prefix.unwrap_or(name))
}

/// The nearest folder, from this one up, that holds a `.git`.
pub(crate) fn repository_root(folder: &Path) -> Option<&Path> {
    folder
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
}

/// The name as a scope: lowercase, without leading dots.
pub(crate) fn normalize(name: &str) -> String {
    name.to_lowercase().trim_start_matches('.').to_owned()
}

fn scope_folders(vault: &Path) -> Result<Vec<String>, Failure> {
    let unreadable = |error| Failure::VaultUnreadable(vault.to_path_buf(), error);
    let entries = match fs::read_dir(vault.join("notes")) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries.map_err(unreadable)?,
    };
    let mut scopes = Vec::new();
    for entry in entries {
        let entry = entry.map_err(unreadable)?;
        if entry.file_type().map_err(unreadable)?.is_dir() {
            scopes.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(scopes)
}
