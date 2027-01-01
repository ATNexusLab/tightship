//! Selects the release for each incoming session event.

use super::super::{
    at,
    provider::status_line,
    store::{active_release, installed_root, platform_binary, release_root},
};
use super::{
    Lease, Lifecycle,
    activation::{activate, recover},
    installation, lock,
    processes::{owner, process_table, running_from},
    retention::cleanup,
};
use crate::{
    hook::{self, Event, Kind},
    install::Error,
    update::state,
};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn on_event(
    data: &Path,
    running_hook: &Path,
    event: &Event,
) -> Result<Option<(PathBuf, Option<String>)>, Error> {
    let _lock = lock(data)?;
    let mut record = Lifecycle::read(data)?;
    if event.kind == Kind::End {
        record.sessions.remove(&event.id);
        record.write(data)?;
        return Ok(None);
    }

    let (mut active, release) = active_release(data)?;
    let processes = process_table(data)?;
    record.forget_ended_sessions(&processes);
    let options = crate::options::load()?;
    let mut install = installation(data, &release)?;
    let owner = owner(&processes, &install.provider);
    if event.kind != Kind::Compact
        && let Err(error) =
            status_line::sync(&install, options.status_line.then_some(release.as_path()))
    {
        eprintln!("error: {error}");
    }
    if event.kind != Kind::Compact {
        let free = record.sessions.is_empty()
            && !running_from(&processes, &release)
            && !running_from(&processes, &install.cache_root());
        let can_recover = free
            || record
                .activating
                .as_ref()
                .is_some_and(|entry| entry.to == active);
        if can_recover && let Err(error) = recover(&mut record, &mut install, &active) {
            eprintln!("error: {error}");
        }
        if free && options.auto_update && record.activating.is_none() {
            match activate(&mut record, &mut install, &active) {
                Ok(version) => active = version,
                Err(error) => {
                    eprintln!("error: {error}");
                    active = active_release(data)?.0;
                }
            }
        }
    }
    let lease = record
        .sessions
        .entry(event.id.clone())
        .or_insert_with(|| Lease {
            version: active.clone(),
            owner,
        });
    let selected = release_root(data, &lease.version)?;
    record.write(data)?;
    if event.kind == Kind::Compact {
        return Ok(Some((selected, None)));
    }
    let vault = options
        .vault_folder
        .as_deref()
        .and_then(|vault| fs::canonicalize(vault).ok());
    if let Err(error) = cleanup(
        data,
        &active,
        running_hook,
        vault.as_deref(),
        &record,
        &processes,
    ) {
        eprintln!("error: {error}");
    }
    let mut checked = state::read(data);
    let notice = if record.activating.is_none() {
        let notice = checked.notice.take();
        if notice.is_some() {
            state::write(data, &checked)?;
        }
        notice.map(|notice| notice.text())
    } else {
        None
    };
    if options.auto_update && record.pending.is_none() && checked.is_check_due() {
        let root = release_root(data, &active)?;
        let mut command = Command::new(root.join(platform_binary()?));
        command.env("TIGHTSHIP_ROOT", &root);
        if let Err(error) = crate::update::spawn_update(command, data) {
            eprintln!("error: {error}");
        }
    }
    Ok(Some((selected, notice)))
}

/// Handles the installed lifecycle event and sends context through the selected release.
///
/// # Errors
///
/// When the input or context cannot be read, or the selected handler fails.
pub(crate) fn session() -> Result<(), Error> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let release = installed_root(&data)?;
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut input)
        .map_err(|error| crate::hook::Error::SessionInputInvalid(error.to_string()))?;
    let event = Event::read(input.as_slice())?;
    let (selected, notice) = match on_event(&data, &release, &event) {
        Ok(Some(result)) => result,
        Ok(None) => return Ok(()),
        Err(error) => {
            eprintln!("error: {error}");
            return hook::session_context(&release, &event, None).map_err(Error::from);
        }
    };
    if release == selected {
        return hook::session_context(&release, &event, notice.as_deref()).map_err(Error::from);
    }
    let binary = selected.join(platform_binary()?);
    let mut command = Command::new(&binary);
    command
        .args(["hook", "installed-context"])
        .env("TIGHTSHIP_ROOT", &selected)
        .stdin(Stdio::piped());
    if let Some(notice) = notice {
        command.arg("--notice").arg(notice);
    }
    let mut child = command.spawn().map_err(|error| at(&binary, error))?;
    let sent = child
        .stdin
        .take()
        .expect("context stdin is piped")
        .write_all(&input);
    let status = child.wait().map_err(|error| at(&binary, error))?;
    sent.map_err(|error| at(&binary, error))?;
    if !status.success() {
        return Err(at(&binary, format!("session context handler {status}")));
    }
    Ok(())
}
