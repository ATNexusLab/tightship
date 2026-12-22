//! Runs the provider and updates its local marketplace registration.

use super::super::{
    at,
    metadata::{Installation, required_text},
    problem,
    store::RELEASES,
};
use crate::{
    install::Error,
    system::files::{read_if_present, strip_byte_order_mark},
    update::Manifest,
};
use serde_json::{Value, json};
#[cfg(windows)]
use std::env;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

impl Installation {
    pub(in crate::install) fn command(&self, arguments: &[&str]) -> Result<Vec<u8>, Error> {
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

    pub(in crate::install) fn add_marketplace(&self) -> Result<(), Error> {
        let root = self
            .data
            .to_str()
            .ok_or_else(|| at(&self.data, "path is not UTF-8"))?;
        self.command(&["plugin", "marketplace", "add", root])?;
        Ok(())
    }

    pub(in crate::install) fn select(&self, manifest: &Manifest) -> Result<(), Error> {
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

    pub(in crate::install) fn owns_registration(&self) -> Result<bool, Error> {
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

    pub(in crate::install) fn config(&self) -> Result<toml::Table, Error> {
        let file = self.home.join("config.toml");
        read_if_present(&file)
            .map_err(|error| at(&file, error))?
            .map(|text| toml::from_str(strip_byte_order_mark(&text)))
            .transpose()
            .map(|config| config.unwrap_or_default())
            .map_err(|error| at(&file, error))
    }

    pub(in crate::install) fn set_marketplace(&mut self, version: &str) {
        self.marketplace["plugins"][0]["source"]["path"] = json!(format!("./{RELEASES}/{version}"));
    }

    pub(in crate::install) fn cache_root(&self) -> PathBuf {
        self.home.join("plugins/cache").join(&self.name).join(
            self.marketplace["plugins"][0]["name"]
                .as_str()
                .unwrap_or_default(),
        )
    }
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
