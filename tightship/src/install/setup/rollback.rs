//! Restores the previous installation after a failed setup attempt.

use super::super::{at, configuration::restore, metadata::Installation, problem};
use super::Prepared;
use crate::{
    install::Error,
    system::files::{read_if_present, remove_file_if_present, remove_folder_if_present},
    update::Manifest,
};
use std::path::PathBuf;

pub(super) struct Snapshot {
    pub(super) file: PathBuf,
    before: Option<String>,
}

impl Snapshot {
    pub(super) fn read(file: PathBuf) -> Result<Self, Error> {
        let before = read_if_present(&file).map_err(|error| at(&file, error))?;
        Ok(Self { file, before })
    }

    pub(super) fn text(&self) -> Option<&str> {
        self.before.as_deref()
    }

    fn restore(&self) -> Result<(), Error> {
        restore(&self.file, self.before.as_deref())
    }
}

pub(super) enum Action<'a> {
    RestoreFile(&'a Snapshot),
    RemoveSelection,
    Registration,
}

impl Action<'_> {
    fn undo(self, install: &Installation) -> Result<(), Error> {
        match self {
            Self::RestoreFile(file) => file.restore(),
            Self::RemoveSelection => install
                .command(&["plugin", "remove", &install.selector])
                .map(drop),
            Self::Registration => {
                if let Ok(true) = install.owns_registration() {
                    install.command(&["plugin", "marketplace", "remove", &install.name])?;
                }
                Ok(())
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Rollback<'a> {
    actions: Vec<Action<'a>>,
    previous_selection: Option<&'a Manifest>,
}

impl<'a> Rollback<'a> {
    pub(super) fn record(&mut self, action: Action<'a>) {
        self.actions.push(action);
    }

    pub(super) fn record_selection(&mut self, previous: Option<&'a Manifest>) {
        match previous {
            Some(previous) => self.previous_selection = Some(previous),
            None => self.record(Action::RemoveSelection),
        }
    }

    pub(super) fn undo(self, install: &Installation, prepared: &Prepared, cause: Error) -> Error {
        let mut failures: Vec<String> = self
            .actions
            .into_iter()
            .rev()
            .filter_map(|action| action.undo(install).err())
            .map(|error| error.to_string())
            .collect();
        // Reselecting an earlier release needs its marketplace descriptor restored first.
        if let Some(previous) = self.previous_selection
            && let Err(error) = install.select(previous)
        {
            failures.push(error.to_string());
        }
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
