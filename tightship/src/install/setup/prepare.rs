//! Validates installation inputs and captures the files that rollback may restore.

use super::super::{
    at,
    configuration::read_json,
    lifecycle,
    metadata::Installation,
    provider::hooks::{hook_command, prepare_hook},
    store::{ACTIVE, LAUNCHER, RELEASES, release_root},
};
use super::{Arguments, rollback::Snapshot};
use crate::{install::Error, system::files::read_if_present, update::Manifest};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(super) struct Prepared {
    pub(super) replace: bool,
    pub(super) registered: bool,
    pub(super) previous: Option<Manifest>,
    pub(super) release: PathBuf,
    pub(super) candidate_is_new: bool,
    pub(super) launcher: PathBuf,
    pub(super) launcher_is_new: bool,
    pub(super) options: String,
    pub(super) hooks: Value,
    pub(super) active: Snapshot,
    pub(super) options_file: Snapshot,
    pub(super) hooks_file: Snapshot,
    pub(super) marketplace: Snapshot,
}

pub(super) fn prepare(
    install: &mut Installation,
    manifest: &Manifest,
    version: &str,
    arguments: &Arguments,
) -> Result<Prepared, Error> {
    let data = &install.data;
    let replace = lifecycle::check_reinstall(install, version)?;
    let registered = install.owns_registration()?;
    let active = data.join(ACTIVE);
    let previous_version = read_if_present(&active).map_err(|error| at(&active, error))?;
    let previous = previous_version
        .as_deref()
        .map(|version| {
            let release = release_root(data, version)?;
            Manifest::read(&release.join(&install.manifest)).map_err(Error::from)
        })
        .transpose()?;
    let release = data.join(RELEASES).join(version);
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
    install.set_marketplace(version);

    Ok(Prepared {
        replace,
        registered,
        previous,
        release,
        candidate_is_new,
        launcher,
        launcher_is_new,
        options,
        hooks,
        active: Snapshot::new(active, previous_version),
        options_file: Snapshot::new(options_file, options_before),
        hooks_file: Snapshot::new(install.hooks_file.clone(), hooks_before),
        marketplace: Snapshot::new(install.marketplace_file.clone(), marketplace_before),
    })
}

fn options_text(file: &Path, arguments: &Arguments) -> Result<String, Error> {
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
