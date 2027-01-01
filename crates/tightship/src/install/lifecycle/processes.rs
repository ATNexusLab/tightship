//! Identifies provider sessions and detects processes still using a release.

use std::{fs, path::Path};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use super::{super::at, Owner};
use crate::install::Error;

pub(super) fn process_table(data: &Path) -> Result<System, Error> {
    let mut processes = System::new()
        .map_err(|error| at(data, format!("cannot list the running processes: {error}")))?;
    processes.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    Ok(processes)
}

pub(super) fn owner(processes: &System, provider: &Path) -> Option<Owner> {
    let host = provider.file_stem()?.to_str()?.to_ascii_lowercase();
    let variants = format!("{host}-");
    let mut pid = Pid::from_u32(std::process::id());
    while let Some(process) = processes.process(pid) {
        let name = process.name().to_string_lossy().to_ascii_lowercase();
        let name = name.strip_suffix(".exe").unwrap_or(&name);
        if (name == host || name.starts_with(&variants)) && process.start_time() != 0 {
            return Some(Owner {
                pid: pid.as_u32(),
                started: process.start_time(),
            });
        }
        let parent = process.parent()?;
        if parent == pid {
            return None;
        }
        pid = parent;
    }
    None
}

pub(super) fn running_from(processes: &System, path: &Path) -> bool {
    let root = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    processes.processes().iter().any(|(pid, process)| {
        pid.as_u32() != std::process::id()
            && process.exe().is_some_and(|exe| {
                exe.starts_with(path)
                    || fs::canonicalize(exe).is_ok_and(|exe| exe.starts_with(&root))
            })
    })
}
