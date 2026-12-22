//! Schedules detached release checks when they become due.

use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

use super::state::State;
use crate::update::Error;

/// Starts a check when automatic updates are enabled and the previous check is stale.
///
/// # Errors
///
/// When options cannot be loaded or the process cannot start.
pub(crate) fn check_when_due(state: &State, data: &Path) -> Result<(), Error> {
    if !crate::options::load()?.auto_update || !state.is_check_due() {
        return Ok(());
    }
    let binary = env::current_exe().map_err(Error::StartFailed)?;
    spawn(Command::new(binary), data)
}

/// Starts an updater in the background with the shared data path.
///
/// # Errors
///
/// When the child process cannot start.
pub(crate) fn spawn(mut command: Command, data: &Path) -> Result<(), Error> {
    command
        .arg("update")
        .env("TIGHTSHIP_DATA", data)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.spawn().map_err(Error::StartFailed)?;
    Ok(())
}
