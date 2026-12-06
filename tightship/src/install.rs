//! Installs a versioned local marketplace plugin and dispatches its stable user hook.

mod configuration;
mod hooks;
mod lifecycle;
mod metadata;
mod removal;
mod staging;
mod status_line;

pub(crate) use lifecycle::{prepare_update, session};
pub(crate) use removal::uninstall;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use self::configuration::{read_json, restore, write_atomic, write_json};
use self::hooks::{hook_command, prepare_hook};
use self::metadata::Installation;
use self::staging::{stage_launcher, stage_release};

use clap::{ArgAction, Args};
use serde_json::json;

use crate::failure::Failure;
use crate::system::files::{read_if_present, remove_file_if_present, remove_folder_if_present};
use crate::update::{Manifest, state};

const ACTIVE: &str = "active-version";
const RELEASES: &str = "releases";
#[cfg(windows)]
const LAUNCHER: &str = "session-launcher.exe";
#[cfg(not(windows))]
const LAUNCHER: &str = "session-launcher";

/// The staged plugin and options passed by either installer.
#[derive(Args)]
pub(crate) struct Arguments {
    source: PathBuf,
    home: PathBuf,
    #[arg(long, action = ArgAction::Set)]
    contract: bool,
    #[arg(long, action = ArgAction::Set)]
    memory: bool,
    #[arg(long, action = ArgAction::Set)]
    status_line: bool,
    #[arg(long, action = ArgAction::Set)]
    auto_update: bool,
    #[arg(long, default_value = "")]
    vault_folder: String,
    #[arg(long)]
    init_vault: Option<PathBuf>,
}

/// Stages and activates a local plugin with the requested options.
///
/// # Errors
///
/// When the release, provider result, or user configuration is invalid, or a file or process fails.
pub(crate) fn run(arguments: &Arguments) -> Result<(), Failure> {
    let mut install = Installation::from_release(&arguments.source, &arguments.home)?;
    let manifest = Manifest::read(&arguments.source.join(&install.manifest))?;
    let version = manifest.version.to_string();
    let data = &install.data;
    let _lock = state::lock(data)?
        .ok_or_else(|| problem("another Tightship installation or update is running"))?;
    let _session_lock = lifecycle::lock(data)?;
    let replace = lifecycle::check_reinstall(&install, &version)?;
    let registered = install.owns_registration()?;
    let active = data.join(ACTIVE);
    let previous_version = read_if_present(&active).map_err(|error| at(&active, error))?;
    let previous = previous_version
        .as_deref()
        .map(|version| {
            let release = release_root(data, version)?;
            Manifest::read(&release.join(&install.manifest))
        })
        .transpose()?;
    let release = data.join(RELEASES).join(&version);
    if release.exists() {
        let existing = Manifest::read(&release.join(&install.manifest))?;
        if existing.version != manifest.version
            || existing.name != manifest.name
            || existing.repository != manifest.repository
        {
            return Err(at(
                &release,
                "the stored release does not match the candidate",
            ));
        }
    }
    let candidate_is_new = !release.exists();
    let launcher = data.join(LAUNCHER);
    let launcher_is_new = !launcher.exists();
    let options_file = data.join("options.toml");
    let options = options_text(&options_file, arguments)?;
    let mut hooks = read_json(&install.hooks_file)?;
    let command = hook_command(&launcher)?;
    prepare_hook(
        &mut hooks,
        "SessionStart",
        &mut install.session_start,
        (&command, &launcher),
        &install.hooks_file,
    )?;
    let mut session_end = json!({ "hooks": [{ "type": "command", "timeout": 3 }] });
    prepare_hook(
        &mut hooks,
        "SessionEnd",
        &mut session_end,
        (&command, &launcher),
        &install.hooks_file,
    )?;
    let marketplace_before = read_if_present(&install.marketplace_file)
        .map_err(|error| at(&install.marketplace_file, error))?;
    let hooks_before =
        read_if_present(&install.hooks_file).map_err(|error| at(&install.hooks_file, error))?;
    let options_before =
        read_if_present(&options_file).map_err(|error| at(&options_file, error))?;
    install.set_marketplace(&version);

    let mut marketplace_written = false;
    let mut registration_attempted = false;
    let mut selection_attempted = false;
    let mut hooks_written = false;
    let mut options_written = false;
    let mut active_written = false;
    let result = (|| {
        if candidate_is_new {
            stage_release(&arguments.source, &release)?;
        }
        if launcher_is_new {
            let executable = env::current_exe().map_err(|error| at(&launcher, error))?;
            stage_launcher(&executable, &launcher)?;
        }
        write_json(&install.marketplace_file, &install.marketplace)?;
        marketplace_written = true;
        if !registered {
            registration_attempted = true;
            install.add_marketplace()?;
        }
        if replace {
            selection_attempted = true;
            install.select(&manifest)?;
        }
        if let Some(folder) = &arguments.init_vault
            && !folder.is_dir()
        {
            crate::vault::init(folder)?;
        }
        write_json(&install.hooks_file, &hooks)?;
        hooks_written = true;
        write_atomic(&options_file, options.as_bytes())?;
        options_written = true;
        write_atomic(&active, format!("{version}\n").as_bytes())?;
        active_written = true;
        status_line::sync(&install, arguments.status_line.then_some(release.as_path()))
    })();
    if let Err(error) = result {
        let mut rollback = Vec::new();
        if active_written {
            rollback.push(restore(&active, previous_version.as_deref()));
        }
        if options_written {
            rollback.push(restore(&options_file, options_before.as_deref()));
        }
        if hooks_written {
            rollback.push(restore(&install.hooks_file, hooks_before.as_deref()));
        }
        if selection_attempted && previous.is_none() {
            rollback.push(
                install
                    .command(&["plugin", "remove", &install.selector])
                    .map(drop),
            );
        }
        if registration_attempted && let Ok(true) = install.owns_registration() {
            rollback.push(
                install
                    .command(&["plugin", "marketplace", "remove", &install.name])
                    .map(drop),
            );
        }
        if marketplace_written {
            rollback.push(restore(
                &install.marketplace_file,
                marketplace_before.as_deref(),
            ));
        }
        if selection_attempted && let Some(previous) = &previous {
            rollback.push(install.select(previous));
        }
        let failures: Vec<String> = rollback
            .into_iter()
            .filter_map(Result::err)
            .map(|failure| failure.to_string())
            .collect();
        if !failures.is_empty() {
            return Err(problem(format!(
                "{error}; rollback: {}",
                failures.join("; ")
            )));
        }
        if candidate_is_new {
            remove_folder_if_present(&release).map_err(|cause| at(&release, cause))?;
        }
        if launcher_is_new {
            remove_file_if_present(&launcher).map_err(|cause| at(&launcher, cause))?;
        }
        return Err(error);
    }
    Ok(())
}

/// Launches the version selected by the installer, forwarding standard input and output.
///
/// # Errors
///
/// When the active release is unreadable or its session handler fails.
pub(crate) fn dispatch() -> Result<(), Failure> {
    let launcher = env::current_exe().map_err(|error| at(Path::new(LAUNCHER), error))?;
    let data = launcher
        .parent()
        .ok_or_else(|| at(&launcher, "no data directory"))?;
    let active = data.join(ACTIVE);
    let version = fs::read_to_string(&active).map_err(|error| at(&active, error))?;
    let release = release_root(data, &version)?;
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
pub(crate) fn context(notice: Option<&str>) -> Result<(), Failure> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let release = installed_root(&data)?;
    let input = crate::hook::Event::read(io::stdin().lock())?;
    crate::hook::session_context(&release, &input, notice)
}

fn installed_root(data: &Path) -> Result<PathBuf, Failure> {
    let release = crate::system::env::variable("TIGHTSHIP_ROOT")?;
    let version = release
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| at(&release, "missing release version"))?;
    if release != release_root(data, version)? {
        return Err(at(&release, "session handler is outside the release store"));
    }
    Ok(release)
}

fn release_root(data: &Path, version: &str) -> Result<PathBuf, Failure> {
    let version = version.trim();
    if !crate::update::Version::parse(version).is_some_and(|parsed| parsed.to_string() == version) {
        return Err(at(&data.join(ACTIVE), "invalid release version"));
    }
    Ok(data.join(RELEASES).join(version))
}

fn platform_binary() -> Result<PathBuf, Failure> {
    let platform = match (env::consts::OS, env::consts::ARCH) {
        ("macos", _) => "macos",
        ("windows", _) => "windows-x64",
        ("linux", "x86_64") => "linux-x64",
        ("linux", "aarch64") => "linux-arm64",
        (system, machine) => {
            return Err(problem(format!("unsupported platform {system} {machine}")));
        }
    };
    Ok(Path::new("bin")
        .join(platform)
        .join(format!("tightship{}", env::consts::EXE_SUFFIX)))
}

fn options_text(file: &Path, arguments: &Arguments) -> Result<String, Failure> {
    let mut options = read_if_present(file)
        .map_err(|error| at(file, error))?
        .map(|text| toml::from_str::<toml::Table>(&text))
        .transpose()
        .map_err(|error| at(file, error))?
        .unwrap_or_default();
    for (key, value) in [
        ("contract", arguments.contract),
        ("memory", arguments.memory),
        ("status_line", arguments.status_line),
        ("auto_update", arguments.auto_update),
    ] {
        options.insert(key.to_owned(), toml::Value::Boolean(value));
    }
    if !arguments.vault_folder.is_empty() {
        options.insert(
            "vault_folder".to_owned(),
            toml::Value::String(arguments.vault_folder.clone()),
        );
    }
    toml::to_string(&options).map_err(|error| at(file, error))
}

fn at(path: &Path, detail: impl std::fmt::Display) -> Failure {
    problem(format!("{}: {detail}", path.display()))
}

fn problem(detail: impl Into<String>) -> Failure {
    Failure::LocalInstall(detail.into())
}
