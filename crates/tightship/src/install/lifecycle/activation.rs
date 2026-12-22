//! Applies a pending release and recovers interrupted activation.

use crate::install::Error;
use crate::update::{Manifest, Version, state};

use super::super::configuration::{write_atomic, write_json};
use super::super::{
    at,
    metadata::Installation,
    problem,
    store::{ACTIVE, release_root},
};
use super::{Activation, Lifecycle};

pub(super) fn recover(
    record: &mut Lifecycle,
    install: &mut Installation,
    active: &str,
) -> Result<(), Error> {
    let Some(transaction) = &record.activating else {
        return Ok(());
    };
    if active == transaction.to {
        finish_activation(install, transaction)?;
        record.pending = None;
    } else if active == transaction.from {
        restore_selection(install, &transaction.from)?;
    } else {
        return Err(at(
            &install.data,
            "active release differs from the recorded activation",
        ));
    }
    record.activating = None;
    record.write(&install.data)
}

fn finish_activation(install: &Installation, transaction: &Activation) -> Result<(), Error> {
    let data = &install.data;
    let prior = Manifest::read(&release_root(data, &transaction.from)?.join(&install.manifest))?;
    let selected =
        Version::parse(&transaction.to).ok_or_else(|| at(data, "invalid activated version"))?;
    let mut checked = state::read(data);
    checked.notice = Some(state::Notice::updated(
        selected,
        checked.notice.as_ref(),
        &prior,
    ));
    checked.error = None;
    state::write(data, &checked).map_err(Error::from)
}

fn restore_selection(install: &mut Installation, version: &str) -> Result<(), Error> {
    if !install.owns_registration()? {
        return Err(at(
            &install.data,
            "marketplace registration is missing during rollback",
        ));
    }
    let prior = Manifest::read(&release_root(&install.data, version)?.join(&install.manifest))?;
    select_release(install, version, &prior)
}

fn select_release(
    install: &mut Installation,
    version: &str,
    manifest: &Manifest,
) -> Result<(), Error> {
    install.set_marketplace(version);
    write_json(&install.marketplace_file, &install.marketplace)?;
    install.select(manifest)
}

pub(super) fn activate(
    record: &mut Lifecycle,
    install: &mut Installation,
    active: &str,
) -> Result<String, Error> {
    let Some(candidate) = record.pending.clone() else {
        return Ok(active.to_owned());
    };
    let manifest =
        Manifest::read(&release_root(&install.data, &candidate)?.join(&install.manifest))?;
    if Version::parse(active).is_some_and(|current| manifest.version <= current) {
        record.pending = None;
        record.write(&install.data)?;
        return Ok(active.to_owned());
    }
    if manifest.version.to_string() != candidate || !install.owns_registration()? {
        return Err(at(
            &install.data,
            "candidate or marketplace registration changed before activation",
        ));
    }
    record.activating = Some(Activation {
        from: active.to_owned(),
        to: candidate.clone(),
    });
    record.write(&install.data)?;
    let activation = select_release(install, &candidate, &manifest).and_then(|()| {
        write_atomic(
            &install.data.join(ACTIVE),
            format!("{candidate}\n").as_bytes(),
        )
    });
    if let Err(error) = activation {
        return match recover(record, install, active) {
            Ok(()) => Err(error),
            Err(rollback) => Err(problem(format!("{error}; rollback: {rollback}"))),
        };
    }
    recover(record, install, &candidate)?;
    Ok(candidate)
}
