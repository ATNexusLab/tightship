//! The date of the vault's last full lint, kept in the vault so that every machine shares it.

use std::fs;
use std::path::Path;

use jiff::civil::Date;

use crate::system::files::read_if_present;
use crate::vault::Error;

/// The file under the vault that holds the date.
pub(in crate::vault) const FILE: &str = ".tightship/lint.toml";

/// Days without a full lint after which the session start asks for one.
pub(in crate::vault) const NOTICE_DAYS: i64 = 30;

/// Records the date as the last full lint.
///
/// # Errors
///
/// When the file cannot be written.
pub(in crate::vault) fn record(vault: &Path, date: Date) -> Result<(), Error> {
    let path = vault.join(FILE);
    let unwritable = |error| Error::NoteUnwritable(path.clone(), error);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(unwritable)?;
    }
    fs::write(&path, text(date)).map_err(unwritable)
}

/// The file's text for the date.
pub(in crate::vault) fn text(date: Date) -> String {
    format!("last = {date}\n")
}

/// The date of the last full lint, or `None` when the vault was never linted or the file is unreadable.
pub(in crate::vault) fn last(vault: &Path) -> Option<Date> {
    parse(&read_if_present(&vault.join(FILE)).ok()??)
}

/// The date the file's text holds.
pub(in crate::vault) fn parse(text: &str) -> Option<Date> {
    let table = text.parse::<toml::Table>().ok()?;
    match table.get("last")? {
        toml::Value::Datetime(datetime) => datetime.date.and_then(|date| {
            Date::new(
                i16::try_from(date.year).ok()?,
                i8::try_from(date.month).ok()?,
                i8::try_from(date.day).ok()?,
            )
            .ok()
        }),
        _ => None,
    }
}
