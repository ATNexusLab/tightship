//! Reading the environment: the plugin's variables and the user's home folder.

use std::env;
use std::path::{Path, PathBuf};

/// The value of a variable the command needs, as a path.
///
/// # Errors
///
/// When the variable is unset or empty.
pub(crate) fn variable(name: &'static str) -> Result<PathBuf, MissingVariable> {
    optional_variable(name).ok_or(MissingVariable(name))
}

/// The value of a variable as a path, or `None` when it is unset or empty.
pub(crate) fn optional_variable(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// The path with a leading `~` replaced by the home folder, when there is one.
pub(crate) fn expand_tilde(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let expanded = if text == "~" {
        home_dir()
    } else {
        text.strip_prefix("~/")
            .or_else(|| text.strip_prefix(r"~\"))
            .and_then(|rest| home_dir().map(|home| home.join(rest)))
    };
    expanded.unwrap_or_else(|| path.to_path_buf())
}

/// The user's home folder: `USERPROFILE` on Windows, then `HOME`.
pub(crate) fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(profile) = optional_variable("USERPROFILE") {
            return Some(profile);
        }
    }
    optional_variable("HOME")
}

/// A required launcher variable was not set.
#[derive(Debug)]
pub(crate) struct MissingVariable(&'static str);

impl std::fmt::Display for MissingVariable {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{} is not set; run tightship through the plugin's bin/tightship",
            self.0
        )
    }
}

impl std::error::Error for MissingVariable {}
