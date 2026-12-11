//! Dispatches native events through the launcher and the selected release.

use super::super::{
    at,
    store::{LAUNCHER, active_release, installed_root, platform_binary},
};
use crate::install::Error;
use std::{env, io, path::Path, process::Command};

/// Launches the version selected by the installer, forwarding standard input and output.
///
/// # Errors
///
/// When the active release is unreadable or its session handler fails.
pub(crate) fn dispatch() -> Result<(), Error> {
    let launcher = env::current_exe().map_err(|error| at(Path::new(LAUNCHER), error))?;
    let data = launcher
        .parent()
        .ok_or_else(|| at(&launcher, "no data directory"))?;
    let (_, release) = active_release(data)?;
    let binary = release.join(platform_binary()?);
    let status = Command::new(&binary)
        .args(["hook", "installed-session"])
        .env("TIGHTSHIP_ROOT", &release)
        .env("TIGHTSHIP_DATA", data)
        .status()
        .map_err(|error| at(&binary, error))?;
    if !status.success() {
        return Err(at(&binary, format!("session handler {status}")));
    }
    Ok(())
}

/// Validates the installed release and handles its session event.
///
/// # Errors
///
/// When the release path or the session input is invalid, or options cannot be loaded.
pub(crate) fn context(notice: Option<&str>) -> Result<(), Error> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let release = installed_root(&data)?;
    let input = crate::hook::Event::read(io::stdin().lock())?;
    crate::hook::session_context(&release, &input, notice).map_err(Error::from)
}
