//! Reads and validates the packaged local installation metadata.

use std::path::{self, Component, Path, PathBuf};

use serde_json::Value;

use crate::install::Error;

use super::configuration::read_json;
use super::{at, problem};

pub(in crate::install) struct Installation {
    pub(in crate::install) home: PathBuf,
    pub(in crate::install) data: PathBuf,
    pub(in crate::install) provider: PathBuf,
    pub(in crate::install) home_environment: String,
    pub(in crate::install) manifest: PathBuf,
    pub(in crate::install) marketplace_file: PathBuf,
    pub(in crate::install) marketplace: Value,
    pub(in crate::install) name: String,
    pub(in crate::install) selector: String,
    pub(in crate::install) hooks_file: PathBuf,
    pub(in crate::install) session_start: Value,
}

impl Installation {
    pub(in crate::install) fn from_release(release: &Path, home: &Path) -> Result<Self, Error> {
        Self::from_metadata(&release.join("local-install.json"), home)
    }

    fn from_metadata(metadata: &Path, home: &Path) -> Result<Self, Error> {
        let input = read_json(metadata)?;
        Self::from_input(&input, metadata, home)
    }

    pub(in crate::install) fn from_input(
        input: &Value,
        metadata: &Path,
        home: &Path,
    ) -> Result<Self, Error> {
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
}

pub(in crate::install) fn required_text<'a>(value: &'a Value, key: &str) -> Result<&'a str, Error> {
    value[key]
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| problem(format!("local plugin metadata is missing {key}")))
}

fn relative_path(input: &Value, key: &str) -> Result<PathBuf, Error> {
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
