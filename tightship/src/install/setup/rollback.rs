//! Restores the previous installation after a failed setup attempt.

use super::super::{at, configuration::restore, metadata::Installation, problem};
use super::Prepared;
use crate::{
    install::Error,
    system::files::{remove_file_if_present, remove_folder_if_present},
    update::Manifest,
};
use std::path::PathBuf;

pub(super) struct Snapshot {
    pub(super) file: PathBuf,
    before: Option<String>,
}

impl Snapshot {
    pub(super) fn new(file: PathBuf, before: Option<String>) -> Self {
        Self { file, before }
    }

    fn restore(&self) -> Result<(), Error> {
        restore(&self.file, self.before.as_deref())
    }
}

pub(super) enum Action<'a> {
    Active(&'a Snapshot),
    Options(&'a Snapshot),
    Hooks(&'a Snapshot),
    RemoveSelection,
    Registration,
    Marketplace(&'a Snapshot),
    PreviousSelection(&'a Manifest),
}

impl Action<'_> {
    fn order(&self) -> u8 {
        match self {
            Self::Active(_) => 0,
            Self::Options(_) => 1,
            Self::Hooks(_) => 2,
            Self::RemoveSelection => 3,
            Self::Registration => 4,
            Self::Marketplace(_) => 5,
            Self::PreviousSelection(_) => 6,
        }
    }

    fn undo(self, install: &Installation) -> Result<(), Error> {
        match self {
            Self::Active(file)
            | Self::Options(file)
            | Self::Hooks(file)
            | Self::Marketplace(file) => file.restore(),
            Self::RemoveSelection => install
                .command(&["plugin", "remove", &install.selector])
                .map(drop),
            Self::Registration => {
                if let Ok(true) = install.owns_registration() {
                    install.command(&["plugin", "marketplace", "remove", &install.name])?;
                }
                Ok(())
            }
            Self::PreviousSelection(previous) => install.select(previous),
        }
    }
}

#[derive(Default)]
pub(super) struct Rollback<'a> {
    actions: Vec<Action<'a>>,
}

impl<'a> Rollback<'a> {
    pub(super) fn record(&mut self, action: Action<'a>) {
        self.actions.push(action);
    }

    pub(super) fn undo(
        mut self,
        install: &Installation,
        prepared: &Prepared,
        cause: Error,
    ) -> Error {
        // Reselecting an earlier release needs its marketplace descriptor restored first.
        self.actions.sort_by_key(Action::order);
        let failures: Vec<String> = self
            .actions
            .into_iter()
            .filter_map(|action| action.undo(install).err())
            .map(|error| error.to_string())
            .collect();
        if !failures.is_empty() {
            return problem(format!("{cause}; rollback: {}", failures.join("; ")));
        }
        if prepared.candidate_is_new
            && let Err(error) = remove_folder_if_present(&prepared.release)
        {
            return at(&prepared.release, error);
        }
        if prepared.launcher_is_new
            && let Err(error) = remove_file_if_present(&prepared.launcher)
        {
            return at(&prepared.launcher, error);
        }
        cause
    }
}
