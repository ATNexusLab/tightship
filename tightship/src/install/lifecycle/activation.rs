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
    let data = install.data.clone();
    if active == transaction.to {
        let prior =
            Manifest::read(&release_root(&data, &transaction.from)?.join(&install.manifest))?;
        let selected =
            Version::parse(active).ok_or_else(|| at(&data, "invalid activated version"))?;
        let mut checked = state::read(&data);
        checked.notice = Some(state::Notice::updated(
            selected,
            checked.notice.as_ref(),
            &prior,
        ));
        checked.error = None;
        state::write(&data, &checked)?;
        record.pending = None;
    } else if active == transaction.from {
        if !install.owns_registration()? {
            return Err(at(
                &data,
                "marketplace registration is missing during rollback",
            ));
        }
        let prior = Manifest::read(&release_root(&data, active)?.join(&install.manifest))?;
        install.set_marketplace(active);
        write_json(&install.marketplace_file, &install.marketplace)?;
        install.select(&prior)?;
    } else {
        return Err(at(
            &data,
            "active release differs from the recorded activation",
        ));
    }
    record.activating = None;
    record.write(&data)
}

pub(super) fn activate(
    record: &mut Lifecycle,
    install: &mut Installation,
    active: &str,
) -> Result<String, Error> {
    let Some(candidate) = record.pending.clone() else {
        return Ok(active.to_owned());
    };
    let data = install.data.clone();
    let manifest = Manifest::read(&release_root(&data, &candidate)?.join(&install.manifest))?;
    if Version::parse(active).is_some_and(|current| manifest.version <= current) {
        record.pending = None;
        record.write(&data)?;
        return Ok(active.to_owned());
    }
    if manifest.version.to_string() != candidate || !install.owns_registration()? {
        return Err(at(
            &data,
            "candidate or marketplace registration changed before activation",
        ));
    }
    record.activating = Some(Activation {
        from: active.to_owned(),
        to: candidate.clone(),
    });
    record.write(&data)?;
    install.set_marketplace(&candidate);
    let activation = (|| {
        write_json(&install.marketplace_file, &install.marketplace)?;
        install.select(&manifest)?;
        write_atomic(&data.join(ACTIVE), format!("{candidate}\n").as_bytes())
    })();
    if let Err(error) = activation {
        return match recover(record, install, active) {
            Ok(()) => Err(error),
            Err(rollback) => Err(problem(format!("{error}; rollback: {rollback}"))),
        };
    }
    recover(record, install, &candidate)?;
    Ok(candidate)
}
