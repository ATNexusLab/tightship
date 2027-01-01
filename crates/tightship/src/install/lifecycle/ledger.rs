//! Persists pending activations and the release owned by each live session.

use super::super::{at, configuration::write_atomic};
use crate::{install::Error, system::files::read_if_present};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    path::Path,
};
use sysinfo::{Pid, System};

const LEDGER: &str = "lifecycle.json";

#[derive(Default, Deserialize, Serialize)]
pub(super) struct Lifecycle {
    pub(super) pending: Option<String>,
    pub(super) activating: Option<Activation>,
    pub(super) sessions: BTreeMap<String, Lease>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Activation {
    pub(super) from: String,
    pub(super) to: String,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Lease {
    pub(super) version: String,
    pub(super) owner: Option<Owner>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Owner {
    pub(super) pid: u32,
    pub(super) started: u64,
}

impl Lifecycle {
    pub(super) fn read(data: &Path) -> Result<Self, Error> {
        let file = data.join(LEDGER);
        read_if_present(&file)
            .map_err(|error| at(&file, error))?
            .map(|text| serde_json::from_str(&text))
            .transpose()
            .map(|record| record.unwrap_or_default())
            .map_err(|error| at(&file, error))
    }

    pub(super) fn write(&self, data: &Path) -> Result<(), Error> {
        let file = data.join(LEDGER);
        let bytes = serde_json::to_vec(self).map_err(|error| at(&file, error))?;
        write_atomic(&file, &bytes)
    }

    pub(super) fn forget_ended_sessions(&mut self, processes: &System) {
        if processes
            .process(Pid::from_u32(std::process::id()))
            .is_none()
        {
            return;
        }
        self.sessions.retain(|_, lease| {
            lease.owner.as_ref().is_none_or(|owner| {
                processes
                    .process(Pid::from_u32(owner.pid))
                    .is_some_and(|process| {
                        let started = process.start_time();
                        started == 0 || started == owner.started
                    })
            })
        });
    }
}

/// Serializes lifecycle changes without holding the lock over a release download.
///
/// # Errors
///
/// When the lock file cannot be opened or acquired.
pub(in crate::install) fn lock(data: &Path) -> Result<File, Error> {
    let path = data.join("lifecycle.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|error| at(&path, error))?;
    file.lock().map_err(|error| at(&path, error))?;
    Ok(file)
}
