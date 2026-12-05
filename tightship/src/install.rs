//! Installs a versioned local marketplace plugin and dispatches its stable user hook.

mod lifecycle;
mod removal;
mod status_line;

pub use lifecycle::{prepare_update, session};
pub use removal::uninstall;

use std::env;
use std::fs;
use std::io;
use std::path::{self, Component, Path, PathBuf};
use std::process::Command;

use clap::{ArgAction, Args};
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::system::files::{read_if_present, remove_file_if_present, remove_folder_if_present};
use crate::update::{release::Manifest, state};

const ACTIVE: &str = "active-version";
const RELEASES: &str = "releases";
#[cfg(windows)]
const LAUNCHER: &str = "session-launcher.exe";
#[cfg(not(windows))]
const LAUNCHER: &str = "session-launcher";

/// The staged plugin and options passed by either installer.
#[derive(Args)]
pub struct Arguments {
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

struct Installation {
    home: PathBuf,
    data: PathBuf,
    provider: PathBuf,
    home_environment: String,
    manifest: PathBuf,
    marketplace_file: PathBuf,
    marketplace: Value,
    name: String,
    selector: String,
    hooks_file: PathBuf,
    session_start: Value,
}

impl Installation {
    fn load(arguments: &Arguments) -> Result<Self, Failure> {
        Self::from_release(&arguments.source, &arguments.home)
    }

    fn from_release(release: &Path, home: &Path) -> Result<Self, Failure> {
        Self::from_metadata(&release.join("local-install.json"), home)
    }

    fn from_metadata(metadata: &Path, home: &Path) -> Result<Self, Failure> {
        let input = read_json(metadata)?;
        Self::from_input(&input, metadata, home)
    }

    fn from_input(input: &Value, metadata: &Path, home: &Path) -> Result<Self, Failure> {
        let provider = PathBuf::from(required_text(input, "command")?);
        let home_environment = required_text(input, "home_environment")?.to_owned();
        let marketplace = input["marketplace"].clone();
        let name = required_text(&marketplace, "name")?.to_owned();
        let plugin_name = required_text(&marketplace["plugins"][0], "name")?;
        if [&*name, plugin_name].iter().any(|name| {
            !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        }) {
            return Err(at(metadata, "invalid marketplace or plugin name"));
        }
        let selector = format!("{plugin_name}@{name}");
        let home = path::absolute(home).map_err(|error| at(home, error))?;
        let data = home.join("tightship");
        let manifest = relative_path(input, "manifest")?;
        let marketplace_file = data.join(relative_path(input, "marketplace_file")?);
        let hooks_file = home.join(relative_path(input, "hooks_file")?);
        let session_start = input["session_start"].clone();
        required_text(&session_start["hooks"][0], "type")?;
        Ok(Self {
            home,
            data,
            provider,
            home_environment,
            manifest,
            marketplace_file,
            marketplace,
            name,
            selector,
            hooks_file,
            session_start,
        })
    }

    fn command(&self, arguments: &[&str]) -> Result<Vec<u8>, Failure> {
        let output = provider_command(&self.provider)
            .args(arguments)
            .env(&self.home_environment, &self.home)
            .current_dir(&self.data)
            .output()
            .map_err(|error| at(&self.provider, error))?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            return Err(problem(format!(
                "{} {} failed ({}): {}{}",
                self.provider.display(),
                arguments.join(" "),
                output.status,
                detail.trim(),
                if detail.trim().is_empty() {
                    stdout.trim()
                } else {
                    ""
                },
            )));
        }
        Ok(output.stdout)
    }

    fn add_marketplace(&self) -> Result<(), Failure> {
        let root = self
            .data
            .to_str()
            .ok_or_else(|| at(&self.data, "path is not UTF-8"))?;
        self.command(&["plugin", "marketplace", "add", root])?;
        Ok(())
    }

    fn select(&self, manifest: &Manifest) -> Result<(), Failure> {
        let output = self.command(&["plugin", "add", "--json", &self.selector])?;
        let result: Value = serde_json::from_slice(&output)
            .map_err(|error| problem(format!("invalid plugin installation result: {error}")))?;
        let version = manifest.version.to_string();
        if result["pluginId"] != self.selector || result["version"] != version {
            return Err(problem(format!(
                "expected {} at version {version}",
                self.selector
            )));
        }
        let installed = Path::new(required_text(&result, "installedPath")?);
        let installed = Manifest::read(&installed.join(&self.manifest))?;
        if installed.name != manifest.name
            || installed.version != manifest.version
            || installed.repository != manifest.repository
        {
            return Err(problem(format!(
                "installed manifest differs from {}",
                self.selector
            )));
        }
        Ok(())
    }

    fn owns_registration(&self) -> Result<bool, Failure> {
        let config = self.config()?;
        let Some(marketplace) = config
            .get("marketplaces")
            .and_then(|entries| entries.get(&self.name))
        else {
            return Ok(false);
        };
        let registered = marketplace.get("source").and_then(toml::Value::as_str);
        let own_root = fs::canonicalize(&self.data).map_err(|error| at(&self.data, error))?;
        if marketplace.get("source_type").and_then(toml::Value::as_str) == Some("local")
            && registered.and_then(|root| fs::canonicalize(root).ok()) == Some(own_root)
        {
            return Ok(true);
        }
        Err(problem(format!(
            "marketplace {} is already registered to another source",
            self.name
        )))
    }

    fn config(&self) -> Result<toml::Table, Failure> {
        let file = self.home.join("config.toml");
        read_if_present(&file)
            .map_err(|error| at(&file, error))?
            .map(|text| toml::from_str(crate::system::files::strip_byte_order_mark(&text)))
            .transpose()
            .map(|config| config.unwrap_or_default())
            .map_err(|error| at(&file, error))
    }

    fn set_marketplace(&mut self, version: &str) {
        self.marketplace["plugins"][0]["source"]["path"] = json!(format!("./{RELEASES}/{version}"));
    }

    fn cache_root(&self) -> PathBuf {
        self.home.join("plugins/cache").join(&self.name).join(
            self.marketplace["plugins"][0]["name"]
                .as_str()
                .unwrap_or_default(),
        )
    }
}

/// Stages and activates a local plugin with the requested options.
///
/// # Errors
///
/// When the release, provider result, or user configuration is invalid, or a file or process fails.
pub fn run(arguments: &Arguments) -> Result<(), Failure> {
    let mut install = Installation::load(arguments)?;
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
            crate::vault::init::run(folder)?;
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
pub fn dispatch() -> Result<(), Failure> {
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
pub fn context(notice: Option<&str>) -> Result<(), Failure> {
    let data = crate::system::env::variable("TIGHTSHIP_DATA")?;
    let release = installed_root(&data)?;
    let input = crate::hook::session::Event::read(io::stdin().lock())?;
    crate::hook::session::run(&release, &input, notice)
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

fn required_text<'a>(value: &'a Value, key: &str) -> Result<&'a str, Failure> {
    value[key]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| problem(format!("local plugin metadata is missing {key}")))
}

fn relative_path(input: &Value, key: &str) -> Result<PathBuf, Failure> {
    let path = PathBuf::from(required_text(input, key)?);
    if !path
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
    {
        return Err(at(
            &path,
            "expected a relative path inside the installation",
        ));
    }
    Ok(path)
}

fn provider_command(provider: &Path) -> Command {
    #[cfg(windows)]
    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            for extension in ["exe", "cmd"] {
                let program = path.join(provider).with_extension(extension);
                if program.is_file() {
                    return Command::new(program);
                }
            }
        }
    }
    Command::new(provider)
}

fn release_root(data: &Path, version: &str) -> Result<PathBuf, Failure> {
    let version = version.trim();
    if !crate::update::release::Version::parse(version)
        .is_some_and(|parsed| parsed.to_string() == version)
    {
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

fn hook_command(launcher: &Path) -> Result<String, Failure> {
    let path = launcher
        .to_str()
        .ok_or_else(|| at(launcher, "path is not UTF-8"))?;
    #[cfg(windows)]
    let command = {
        if path.contains(['%', '"', '\r', '\n']) {
            return Err(at(launcher, "path cannot be quoted for the session hook"));
        }
        format!("\"{path}\" hook dispatch-installed")
    };
    #[cfg(not(windows))]
    let command = format!("'{}' hook dispatch-installed", path.replace('\'', "'\\''"));
    Ok(command)
}

fn owns_handler(handler: &Value, command: &str, launcher: &Path) -> bool {
    let Some(existing) = handler["command"]
        .as_str()
        .filter(|_| handler["type"] == "command")
    else {
        return false;
    };
    if existing == command {
        return true;
    }
    let Some(quoted) = existing.strip_suffix(" hook dispatch-installed") else {
        return false;
    };
    #[cfg(windows)]
    let unquoted = quoted
        .strip_prefix('"')
        .and_then(|path| path.strip_suffix('"'))
        .map(str::to_owned);
    #[cfg(not(windows))]
    let unquoted = quoted
        .strip_prefix('\'')
        .and_then(|path| path.strip_suffix('\''))
        .map(|path| path.replace("'\\''", "'"));
    let Some(path) = unquoted.filter(|path| Path::new(path).is_absolute()) else {
        return false;
    };
    fs::canonicalize(launcher)
        .is_ok_and(|expected| fs::canonicalize(path).is_ok_and(|path| path == expected))
}

fn prepare_hook(
    document: &mut Value,
    event: &str,
    group: &mut Value,
    (command, launcher): (&str, &Path),
    file: &Path,
) -> Result<(), Failure> {
    group["hooks"][0]["command"] = json!(command);
    let root = document
        .as_object_mut()
        .ok_or_else(|| at(file, "expected a JSON object"))?;
    let events = root
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(|| at(file, "expected a hooks object"))?;
    let groups = events
        .entry(event)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| at(file, format!("expected a {event} array")))?;
    if let Some(handler) = groups
        .iter_mut()
        .filter_map(|group| group["hooks"].as_array_mut())
        .flatten()
        .find(|hook| owns_handler(hook, command, launcher))
    {
        if let Some(limit) = group["hooks"][0].get("additionalContextLimit") {
            handler["additionalContextLimit"] = limit.clone();
        }
        return Ok(());
    }
    groups.push(group.clone());
    Ok(())
}

fn read_json(file: &Path) -> Result<Value, Failure> {
    let text = read_if_present(file).map_err(|error| at(file, error))?;
    text.map_or_else(
        || Ok(json!({})),
        |text| {
            serde_json::from_str(crate::system::files::strip_byte_order_mark(&text))
                .map_err(|error| at(file, error))
        },
    )
}

fn write_json(file: &Path, value: &Value) -> Result<(), Failure> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| at(file, error))?;
    bytes.push(b'\n');
    write_atomic(file, &bytes)
}

fn write_atomic(file: &Path, bytes: &[u8]) -> Result<(), Failure> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|error| at(file, error))?;
    }
    let staging = file.with_extension("tightship.tmp");
    fs::write(&staging, bytes).map_err(|error| at(&staging, error))?;
    fs::rename(&staging, file).map_err(|error| at(file, error))
}

fn restore(file: &Path, before: Option<&str>) -> Result<(), Failure> {
    match before {
        Some(backup) => write_atomic(file, backup.as_bytes()),
        None => remove_file_if_present(file).map_err(|error| at(file, error)),
    }
}

fn stage_launcher(source: &Path, launcher: &Path) -> Result<(), Failure> {
    let staging = launcher.with_extension("tightship.tmp");
    fs::copy(source, &staging).map_err(|error| at(&staging, error))?;
    fs::rename(staging, launcher).map_err(|error| at(launcher, error))
}

fn stage_release(source: &Path, release: &Path) -> Result<(), Failure> {
    let staging = release.with_file_name(".installing");
    remove_folder_if_present(&staging).map_err(|error| at(&staging, error))?;
    let result = copy_tree(source, &staging).and_then(|()| fs::rename(&staging, release));
    if let Err(error) = result {
        let _ = remove_folder_if_present(&staging);
        return Err(at(release, error));
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "unsupported entry {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

fn at(path: &Path, detail: impl std::fmt::Display) -> Failure {
    problem(format!("{}: {detail}", path.display()))
}

fn problem(detail: impl Into<String>) -> Failure {
    Failure::LocalInstall(detail.into())
}
