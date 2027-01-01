//! Coordinates release activation and sessions using installed releases.

mod activation;
mod launcher;
mod ledger;
mod pending_update;
mod processes;
mod retention;
mod session;

use self::activation::recover;
use self::ledger::{Activation, Lease, Lifecycle, Owner};
use self::processes::{process_table, running_from};
use super::{
    at,
    metadata::Installation,
    store::{ACTIVE, active_release},
};
use crate::install::Error;
use std::path::Path;

pub(crate) use launcher::{context, dispatch};
pub(super) use ledger::lock;
pub(crate) use pending_update::prepare_update;
pub(crate) use session::session;

fn installation(data: &Path, release: &Path) -> Result<Installation, Error> {
    let home = data
        .parent()
        .ok_or_else(|| at(data, "missing installation home"))?;
    Installation::from_release(release, home)
}

/// Confirms the installation has no live session or installed process.
///
/// # Errors
///
/// When the installation is in use, or its lifecycle record or the running processes cannot be read.
pub(super) fn check_idle(install: &Installation) -> Result<(), Error> {
    let data = &install.data;
    let processes = process_table(data)?;
    let mut record = Lifecycle::read(data)?;
    record.forget_ended_sessions(&processes);
    if !record.sessions.is_empty()
        || running_from(&processes, data)
        || running_from(&processes, &install.cache_root())
    {
        return Err(at(
            data,
            "close running sessions before removing this installation",
        ));
    }
    Ok(())
}

/// Determines whether a manual install may replace the native cache.
///
/// # Errors
///
/// When the release is in use, the running processes cannot be read, or a previous activation cannot be
/// recovered.
pub(super) fn check_reinstall(install: &Installation, version: &str) -> Result<bool, Error> {
    let data = &install.data;
    let mut record = Lifecycle::read(data)?;
    if !data.join(ACTIVE).is_file() {
        return Ok(true);
    }
    let (active, release) = active_release(data)?;
    let processes = process_table(data)?;
    record.forget_ended_sessions(&processes);
    if record.sessions.is_empty()
        && !running_from(&processes, &release)
        && !running_from(&processes, &install.cache_root())
    {
        recover(&mut record, &mut installation(data, &release)?, &active)?;
        return Ok(true);
    }
    if active == version && record.activating.is_none() {
        return Ok(false);
    }
    Err(at(
        data,
        "close running sessions before replacing this installation",
    ))
}
