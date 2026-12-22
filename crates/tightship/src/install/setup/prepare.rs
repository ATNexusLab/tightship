//! Validates installation inputs and captures the files that rollback may restore.

use super::super::{
    at,
    configuration::parse_json,
    lifecycle,
    metadata::Installation,
    provider::hooks::{hook_command, prepare_hook},
    store::{ACTIVE, LAUNCHER, RELEASES, release_root},
};
use super::{Arguments, rollback::Snapshot};
use crate::{install::Error, update::Manifest};
use serde_json::{Value, json};
use std::path::PathBuf;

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
    let active = Snapshot::read(data.join(ACTIVE))?;
    let previous = active
        .text()
        .map(|version| {
            let release = release_root(data, version)?;
            Manifest::read(&release.join(&install.manifest)).map_err(Error::from)
        })
        .transpose()?;
    let release = data.join(RELEASES).join(version);
    let candidate_is_new = !release.exists();
    if !candidate_is_new {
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
    let launcher = data.join(LAUNCHER);
    let launcher_is_new = !launcher.exists();
    let options_file = Snapshot::read(data.join("options.toml"))?;
    let options = options_text(&options_file, arguments)?;
    let hooks_file = Snapshot::read(install.hooks_file.clone())?;
    let mut hooks = parse_json(&hooks_file.file, hooks_file.text())?;
    let command = hook_command(&launcher)?;
    prepare_hook(
        &mut hooks,
        "SessionStart",
        &mut install.session_start,
        (&command, &launcher),
        &hooks_file.file,
    )?;
    let mut session_end = json!({ "hooks": [{ "type": "command", "timeout": 3 }] });
    prepare_hook(
        &mut hooks,
        "SessionEnd",
        &mut session_end,
        (&command, &launcher),
        &hooks_file.file,
    )?;
    let marketplace = Snapshot::read(install.marketplace_file.clone())?;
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
        active,
        options_file,
        hooks_file,
        marketplace,
    })
}

fn options_text(snapshot: &Snapshot, arguments: &Arguments) -> Result<String, Error> {
    let mut options = snapshot
        .text()
        .map(toml::from_str::<toml::Table>)
        .transpose()
        .map_err(|error| at(&snapshot.file, error))?
        .unwrap_or_default();
    for (key, value) in [
        ("contract", arguments.contract),
        ("memory", arguments.memory),
        ("status_line", arguments.status_line),
        ("auto_update", arguments.auto_update),
        ("subscription_billing", arguments.subscription_billing),
    ] {
        options.insert(key.to_owned(), toml::Value::Boolean(value));
    }
    if !arguments.vault_folder.is_empty() {
        options.insert(
            "vault_folder".to_owned(),
            toml::Value::String(arguments.vault_folder.clone()),
        );
    }
    toml::to_string(&options).map_err(|error| at(&snapshot.file, error))
}
