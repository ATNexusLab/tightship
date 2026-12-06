//! Coordinates verified candidates, release activation, and sessions using installed releases.

mod activation;
mod processes;

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, System};

use self::activation::{activate, recover};
use self::processes::{owner, process_table, running_from};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

use super::configuration::{read_json, write_atomic};
use super::metadata::required_text;
use super::{
    ACTIVE, Installation, RELEASES, at, installed_root, platform_binary, release_root, status_line,
};
use crate::failure::Failure;
use crate::hook::{self, Event, Kind};
use crate::system::files::{read_if_present, remove_folder_if_present};
use crate::update::{self, Manifest, Version, state};

const LEDGER: &str = "lifecycle.json";

#[derive(Default, Deserialize, Serialize)]
struct Lifecycle {
    pending: Option<String>,
    activating: Option<Activation>,
    sessions: BTreeMap<String, Lease>,
}

#[derive(Deserialize, Serialize)]
struct Activation {
    from: String,
    to: String,
}

#[derive(Deserialize, Serialize)]
struct Lease {
    version: String,
    owner: Option<Owner>,
}

#[derive(Deserialize, Serialize)]
struct Owner {
    pid: u32,
    started: u64,
}

impl Lifecycle {
    fn read(data: &Path) -> Result<Self, Failure> {
        let file = data.join(LEDGER);
        read_if_present(&file)
            .map_err(|error| at(&file, error))?
            .map(|text| serde_json::from_str(&text))
            .transpose()
            .map(|record| record.unwrap_or_default())
            .map_err(|error| at(&file, error))
    }

    fn write(&self, data: &Path) -> Result<(), Failure> {
        let file = data.join(LEDGER);
        let bytes = serde_json::to_vec(self).map_err(|error| at(&file, error))?;
        write_atomic(&file, &bytes)
    }

    fn forget_ended_sessions(&mut self, processes: &System) {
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
pub(super) fn lock(data: &Path) -> Result<File, Failure> {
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

fn active_release(data: &Path) -> Result<(String, PathBuf), Failure> {
    let file = data.join(ACTIVE);
    let version = fs::read_to_string(&file).map_err(|error| at(&file, error))?;
    let release = release_root(data, &version)?;
    Ok((version.trim().to_owned(), release))
}

fn installation(data: &Path, release: &Path) -> Result<Installation, Failure> {
    let home = data
        .parent()
        .ok_or_else(|| at(data, "missing installation home"))?;
    Installation::from_release(release, home)
}

/// Confirms the installation has no live session or installed process.
///
/// # Errors
///
/// When the installation is in use or its lifecycle record cannot be read.
pub(super) fn check_idle(install: &Installation) -> Result<(), Failure> {
    let data = &install.data;
    let processes = process_table();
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
/// When the release is in use or a previous activation cannot be recovered.
pub(super) fn check_reinstall(install: &Installation, version: &str) -> Result<bool, Failure> {
    let data = &install.data;
    let mut record = Lifecycle::read(data)?;
    if !data.join(ACTIVE).is_file() {
        return Ok(true);
    }
    let (active, release) = active_release(data)?;
    let processes = process_table();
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

/// Downloads a release and makes it available for activation by a later session.
///
/// # Errors
///
/// When the release, installation, or state cannot be verified or written.
pub(crate) fn prepare_update(data: &Path) -> Result<(), Failure> {
    let Some(_update) = state::lock_existing(data)? else {
        return Ok(());
    };
    let (current, install, manifest) = {
        let _lifecycle = lock(data)?;
        let (current, release) = active_release(data)?;
        let install = installation(data, &release)?;
        let manifest = Manifest::read(&release.join(&install.manifest))?;
        let mut checked = state::read(data);
        checked.checked_at = Some(jiff::Timestamp::now());
        checked.error = None;
        state::write(data, &checked)?;
        (current, install, manifest)
    };
    let release = release_root(data, &current)?;
    let metadata = read_json(&release.join("local-install.json"))?;
    let harness = required_text(&metadata, "harness")?;
    let scratch = data.join("update");
    fs::create_dir_all(&scratch).map_err(|error| at(&scratch, error))?;
    let work = tempfile::tempdir_in(&scratch).map_err(|error| at(&scratch, error))?;
    let candidate = update::stage_local(work.path(), &manifest, harness);
    let _lifecycle = lock(data)?;
    let outcome = candidate.and_then(|candidate| {
        let Some((version, candidate)) = candidate else {
            return Ok(None);
        };
        let staged = Manifest::read(&candidate.join(&install.manifest))?;
        if staged.version != version
            || staged.name != manifest.name
            || staged.repository != manifest.repository
        {
            return Err(at(
                &candidate,
                "release manifest differs from the verified release description",
            ));
        }
        let binary = candidate.join(platform_binary()?);
        if !binary.is_file() {
            return Err(at(
                &binary,
                "the verified release has no session handler for this platform",
            ));
        }
        let options = crate::options::load()?;
        if !options.auto_update {
            return Ok(None);
        }
        let mut record = Lifecycle::read(data)?;
        let (active, _) = active_release(data)?;
        if Version::parse(&active).is_some_and(|active| version <= active) {
            return Ok(None);
        }
        let version_text = version.to_string();
        let destination = release_root(data, &version_text)?;
        if record.pending.as_deref() != Some(&version_text) || !destination.is_dir() {
            if let Some(vault) = options.vault_folder
                && let Ok(vault) = fs::canonicalize(vault)
                && fs::canonicalize(&destination)
                    .is_ok_and(|destination| vault.starts_with(destination))
            {
                return Err(at(
                    &destination,
                    "move the vault outside the release directory before updating",
                ));
            }
            remove_folder_if_present(&destination).map_err(|error| at(&destination, error))?;
            fs::rename(&candidate, &destination).map_err(|error| at(&destination, error))?;
        }
        record.pending = Some(version_text);
        record.write(data)?;
        Ok(Some(version))
    });
    let mut checked = state::read(data);
    checked.error = outcome.as_ref().err().map(ToString::to_string);
    if outcome.is_err()
        && let Some(notice) = update::notice_for(&outcome, checked.notice.as_ref(), &manifest)
    {
        checked.notice = Some(notice);
    }
    state::write(data, &checked)?;
    if let Some(version) = outcome? {
        println!(
            "Prepared tightship {version}. It will activate when the previous release is free."
        );
    }
    Ok(())
}

fn cleanup(
    data: &Path,
    active: &str,
    running_hook: &Path,
    vault: Option<&Path>,
    record: &Lifecycle,
    processes: &System,
) -> Result<(), Failure> {
    let store = data.join(RELEASES);
    let entries = fs::read_dir(&store).map_err(|error| at(&store, error))?;
    for entry in entries {
        let entry = entry.map_err(|error| at(&store, error))?;
        let name = entry.file_name();
        let Some(version) = name.to_str() else {
            continue;
        };
        if version == active
            || entry.path() == running_hook
            || record.pending.as_deref() == Some(version)
            || record.activating.is_some()
            || record
                .sessions
                .values()
                .any(|lease| lease.version == version)
            || Version::parse(version).is_none_or(|parsed| parsed.to_string() != version)
            || vault.is_some_and(|vault| {
                fs::canonicalize(entry.path()).is_ok_and(|path| vault.starts_with(path))
            })
            || running_from(processes, &entry.path())
            || !entry
                .file_type()
                .map_err(|error| at(&entry.path(), error))?
                .is_dir()
        {
            continue;
        }
        remove_folder_if_present(&entry.path()).map_err(|error| at(&entry.path(), error))?;
    }
    Ok(())
}

fn on_event(
    data: &Path,
    running_hook: &Path,
    event: &Event,
) -> Result<Option<(PathBuf, Option<String>)>, Failure> {
    let _lock = lock(data)?;
    let mut record = Lifecycle::read(data)?;
    if event.kind == Kind::End {
        record.sessions.remove(&event.id);
        record.write(data)?;
        return Ok(None);
    }

    let (mut active, release) = active_release(data)?;
    let processes = process_table();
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
        if let Err(error) = crate::hook::spawn_update(command, data) {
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
pub(crate) fn session() -> Result<(), Failure> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let release = installed_root(&data)?;
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut input)
        .map_err(|error| Failure::HookSessionInputInvalid(error.to_string()))?;
    let event = Event::read(input.as_slice())?;
    let (selected, notice) = match on_event(&data, &release, &event) {
        Ok(Some(result)) => result,
        Ok(None) => return Ok(()),
        Err(error) => {
            eprintln!("error: {error}");
            return hook::session_context(&release, &event, None);
        }
    };
    if release == selected {
        return hook::session_context(&release, &event, notice.as_deref());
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
