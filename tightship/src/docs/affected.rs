//! Matches changed paths against the documentation's coverage.

use super::{Error, repository::Repository};

/// A document and the changed paths that it covers.
pub(crate) struct Affected {
    pub(crate) path: String,
    pub(crate) changed: Vec<String>,
}

/// Lists the documents affected by the working tree against the given revision.
///
/// # Errors
///
/// When the repository or a doc cannot be read, or Git cannot diff against the revision.
pub(crate) fn run(base: Option<&str>) -> Result<Vec<Affected>, Error> {
    let repository = Repository::open()?;
    let changed = repository.changed(base)?;
    Ok(repository
        .docs()?
        .into_iter()
        .filter_map(|doc| {
            let changed: Vec<_> = changed
                .iter()
                .filter(|file| doc.covers.iter().any(|cover| cover.matches(file)))
                .cloned()
                .collect();
            (!changed.is_empty()).then_some(Affected {
                path: doc.path,
                changed,
            })
        })
        .collect())
}
