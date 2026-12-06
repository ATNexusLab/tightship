//! Resolves local installation metadata and manages its provider registration.

#[cfg(windows)]
use std::env;
use std::{
    fs,
    path::{self, Component, Path, PathBuf},
    process::Command,
};

use serde_json::{Value, json};

use crate::failure::Failure;
use crate::system::files::{read_if_present, strip_byte_order_mark};
use crate::update::Manifest;

use super::configuration::read_json;
use super::{RELEASES, at, problem};

pub(super) struct Installation {
    pub(super) home: PathBuf,
    pub(super) data: PathBuf,
    pub(super) provider: PathBuf,
    home_environment: String,
    pub(super) manifest: PathBuf,
    pub(super) marketplace_file: PathBuf,
    pub(super) marketplace: Value,
    pub(super) name: String,
    pub(super) selector: String,
    pub(super) hooks_file: PathBuf,
    pub(super) session_start: Value,
}

impl Installation {
    pub(super) fn from_release(release: &Path, home: &Path) -> Result<Self, Failure> {
        Self::from_metadata(&release.join("local-install.json"), home)
    }

    fn from_metadata(metadata: &Path, home: &Path) -> Result<Self, Failure> {
        let input = read_json(metadata)?;
        Self::from_input(&input, metadata, home)
    }

    pub(super) fn from_input(input: &Value, metadata: &Path, home: &Path) -> Result<Self, Failure> {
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

    pub(super) fn command(&self, arguments: &[&str]) -> Result<Vec<u8>, Failure> {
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

    pub(super) fn add_marketplace(&self) -> Result<(), Failure> {
        let root = self
            .data
            .to_str()
            .ok_or_else(|| at(&self.data, "path is not UTF-8"))?;
        self.command(&["plugin", "marketplace", "add", root])?;
        Ok(())
    }

    pub(super) fn select(&self, manifest: &Manifest) -> Result<(), Failure> {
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

    pub(super) fn owns_registration(&self) -> Result<bool, Failure> {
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

    pub(super) fn config(&self) -> Result<toml::Table, Failure> {
        let file = self.home.join("config.toml");
        read_if_present(&file)
            .map_err(|error| at(&file, error))?
            .map(|text| toml::from_str(strip_byte_order_mark(&text)))
            .transpose()
            .map(|config| config.unwrap_or_default())
            .map_err(|error| at(&file, error))
    }

    pub(super) fn set_marketplace(&mut self, version: &str) {
        self.marketplace["plugins"][0]["source"]["path"] = json!(format!("./{RELEASES}/{version}"));
    }

    pub(super) fn cache_root(&self) -> PathBuf {
        self.home.join("plugins/cache").join(&self.name).join(
            self.marketplace["plugins"][0]["name"]
                .as_str()
                .unwrap_or_default(),
        )
    }
}

pub(super) fn required_text<'a>(value: &'a Value, key: &str) -> Result<&'a str, Failure> {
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
