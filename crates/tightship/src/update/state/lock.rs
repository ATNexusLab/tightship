//! Coordinates update processes through the persisted lock file.

use crate::{system::files::remove_file_if_present, update::Error};
use std::{
    fs::{self, OpenOptions},
    io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const LOCK: &str = "update.lock";
const ABANDONED_LOCK: Duration = Duration::from_secs(3_600);

/// The lock of a running check, removed when dropped.
pub(crate) struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        // A lock left behind is taken over once it is an hour old.
        let _ = fs::remove_file(&self.0);
    }
}

/// Takes the lock, or returns `None` when another check holds it; a lock an hour old is taken over.
///
/// # Errors
///
/// When the lock file cannot be created or removed.
pub(crate) fn lock(data: &Path) -> Result<Option<Lock>, Error> {
    fs::create_dir_all(data).map_err(|error| Error::StateUnwritable(data.join(LOCK), error))?;
    lock_existing(data)
}

/// Takes the update lock without creating a data directory that has been removed.
///
/// # Errors
///
/// When the lock cannot be created or recovered.
pub(crate) fn lock_existing(data: &Path) -> Result<Option<Lock>, Error> {
    let path = data.join(LOCK);
    let unwritable = |error| Error::StateUnwritable(path.clone(), error);
    for _ in 0..2 {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => return Ok(Some(Lock(path))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let abandoned = fs::metadata(&path)
                    .and_then(|metadata| metadata.modified())
                    .ok()
                    .and_then(|modified| SystemTime::now().duration_since(modified).ok())
                    .is_some_and(|age| age > ABANDONED_LOCK);
                if !abandoned {
                    return Ok(None);
                }
                remove_file_if_present(&path).map_err(unwritable)?;
            }
            Err(error) => return Err(unwritable(error)),
        }
    }
    Ok(None)
}
