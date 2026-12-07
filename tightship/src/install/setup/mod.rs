//! Installs a local release and tracks the changes that may need to be undone.

mod prepare;
mod rollback;
mod staging;

use super::{
    at,
    configuration::{write_atomic, write_json},
    lifecycle,
    metadata::Installation,
    problem,
    provider::status_line,
};
use crate::{
    install::Error,
    update::{Manifest, state},
};
use clap::{ArgAction, Args};
use prepare::Prepared;
use rollback::{Action, Rollback};
use staging::{stage_launcher, stage_release};
use std::{env, path::PathBuf};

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
/// When the release, provider result, or user configuration is invalid, or an operation fails.
pub(crate) fn run(arguments: &Arguments) -> Result<(), Error> {
    let mut install = Installation::from_release(&arguments.source, &arguments.home)?;
    let manifest = Manifest::read(&arguments.source.join(&install.manifest))?;
    let version = manifest.version.to_string();
    let _lock = state::lock(&install.data)?
        .ok_or_else(|| problem("another Tightship installation or update is running"))?;
    let _session_lock = lifecycle::lock(&install.data)?;
    let prepared = prepare::prepare(&mut install, &manifest, &version, arguments)?;
    let mut rollback = Rollback::default();
    if let Err(error) = apply(
        &install,
        &manifest,
        &version,
        arguments,
        &prepared,
        &mut rollback,
    ) {
        return Err(rollback.undo(&install, &prepared, error));
    }
    Ok(())
}

fn apply<'a>(
    install: &Installation,
    manifest: &Manifest,
    version: &str,
    arguments: &Arguments,
    prepared: &'a Prepared,
    rollback: &mut Rollback<'a>,
) -> Result<(), Error> {
    if prepared.candidate_is_new {
        stage_release(&arguments.source, &prepared.release)?;
    }
    if prepared.launcher_is_new {
        let executable = env::current_exe().map_err(|error| at(&prepared.launcher, error))?;
        stage_launcher(&executable, &prepared.launcher)?;
    }
    write_json(&prepared.marketplace.file, &install.marketplace)?;
    rollback.record(Action::Marketplace(&prepared.marketplace));
    if !prepared.registered {
        rollback.record(Action::Registration);
        install.add_marketplace()?;
    }
    if prepared.replace {
        // The provider can change its selection before it reports an error.
        rollback.record(match &prepared.previous {
            Some(previous) => Action::PreviousSelection(previous),
            None => Action::RemoveSelection,
        });
        install.select(manifest)?;
    }
    if let Some(folder) = &arguments.init_vault
        && !folder.is_dir()
    {
        crate::vault::init(folder)?;
    }
    write_json(&prepared.hooks_file.file, &prepared.hooks)?;
    rollback.record(Action::Hooks(&prepared.hooks_file));
    write_atomic(&prepared.options_file.file, prepared.options.as_bytes())?;
    rollback.record(Action::Options(&prepared.options_file));
    write_atomic(&prepared.active.file, format!("{version}\n").as_bytes())?;
    rollback.record(Action::Active(&prepared.active));
    status_line::sync(
        install,
        arguments.status_line.then_some(prepared.release.as_path()),
    )
}
