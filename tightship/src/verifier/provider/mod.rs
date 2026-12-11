//! Loads the configured provider and its isolated session settings.

mod process;

use crate::system::env as plugin_env;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub(super) use process::dispatch;

pub(super) struct Provider {
    pub(super) executable: PathBuf,
    pub(super) home_environment: String,
    pub(super) state_environment: String,
    pub(super) execution_environment: String,
    credential_store: String,
    pub(super) permissions: toml::Table,
}

impl Provider {
    pub(super) fn load(plugin: &Path) -> io::Result<Self> {
        let mut permissions = fs::read_to_string(plugin.join("verifier.toml"))?
            .parse::<toml::Table>()
            .map_err(io::Error::other)?;
        let mut take = |key| match permissions.remove(key) {
            Some(toml::Value::String(value)) if !value.is_empty() => Ok(value),
            _ => Err(io::Error::other(format!(
                "missing verifier configuration {key}"
            ))),
        };
        let home_environment = take("home_environment")?;
        let home_folder = take("home_folder")?;
        let home = plugin_env::optional_variable(&home_environment)
            .or_else(|| plugin_env::home_dir().map(|path| path.join(home_folder)));
        Ok(Self {
            executable: provider_executable(&take("command")?)?,
            home_environment,
            state_environment: take("state_environment")?,
            execution_environment: take("execution_environment")?,
            credential_store: credential_store(home.as_deref()),
            permissions,
        })
    }

    pub(super) fn shell_environment<'a>(&'a self, home: &'a Path) -> [(&'a str, &'a Path); 2] {
        [
            (&self.home_environment, home),
            (&self.state_environment, home),
        ]
    }
}

fn credential_store(home: Option<&Path>) -> String {
    let config = home
        .and_then(|home| fs::read_to_string(home.join("config.toml")).ok())
        .and_then(|text| text.parse::<toml::Table>().ok());
    match config
        .as_ref()
        .and_then(|table| table.get("cli_auth_credentials_store"))
        .and_then(toml::Value::as_str)
    {
        Some(mode @ ("keyring" | "auto")) => mode.to_owned(),
        _ => "file".to_owned(),
    }
}

fn provider_executable(name: &str) -> io::Result<PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    let extensions = if cfg!(windows) {
        &["exe", "cmd"][..]
    } else {
        &[""][..]
    };
    env::split_paths(&path)
        .filter(|directory| directory.is_absolute())
        .flat_map(|directory| {
            extensions
                .iter()
                .map(move |ext| directory.join(name).with_extension(ext))
        })
        .find(|file| file.is_file())
        .ok_or_else(|| io::Error::other(format!("{name} is missing from PATH")))
}
