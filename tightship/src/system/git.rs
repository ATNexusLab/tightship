//! Running `git`, never prompting and printing paths as they are.

use std::path::Path;
use std::process::Command;
use std::{fs, io};

/// Whether a `git` executable is on the `PATH`.
pub(crate) fn is_installed() -> bool {
    let probe = Command::new("git").arg("--version").output();
    !matches!(probe, Err(error) if error.kind() == io::ErrorKind::NotFound)
}

/// A `git` command that runs in the folder, never asks for credentials or opens an editor, and prints
/// paths unquoted.
pub(crate) fn command(folder: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(folder)
        .args(["-c", "core.quotePath=false"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true");
    command
}

/// Runs `git` in the folder and returns what it printed.
///
/// # Errors
///
/// When `git` cannot start or exits with an error; the message is what it printed to stderr.
pub(crate) fn run(folder: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = command(folder)
        .args(arguments)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The nearest folder, from this one up, that holds a `.git`.
pub(crate) fn repository_root(folder: &Path) -> Option<&Path> {
    folder
        .ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
}

/// The current branch, including worktrees that point at a separate Git directory.
pub(crate) fn read_branch(folder: &Path) -> Option<String> {
    let repository = repository_root(folder)?;
    let dot_git = repository.join(".git");
    let git_folder = if dot_git.is_file() {
        let pointer = fs::read_to_string(&dot_git).ok()?;
        let target = pointer.trim();
        repository.join(target.strip_prefix("gitdir: ").unwrap_or(target))
    } else {
        dot_git
    };
    let head = fs::read_to_string(git_folder.join("HEAD")).ok()?;
    head.trim()
        .strip_prefix("ref: refs/heads/")
        .map(str::to_owned)
}
