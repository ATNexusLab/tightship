//! Reads and writes vault notes, reserving IDs under a lock.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use crate::system::git;
use crate::vault::Error;

use super::note::{ID_PREFIX, NewNote, Note, id};

/// The body piped on stdin, trimmed.
///
/// # Errors
///
/// When nothing is piped or the body is empty.
pub(in crate::vault) fn read_body() -> Result<String, Error> {
    let mut body = String::new();
    let stdin = io::stdin();
    if !stdin.is_terminal() {
        stdin
            .lock()
            .read_to_string(&mut body)
            .map_err(|_| Error::NoteBodyMissing)?;
    }
    let body = body.trim();
    if body.is_empty() {
        return Err(Error::NoteBodyMissing);
    }
    Ok(body.to_owned())
}

/// Writes the note with the next free id, under a lock, once `check` passes on the vault's notes read
/// under that lock, so that sessions writing at once each see the notes the others wrote. Returns its
/// path under the vault.
///
/// # Errors
///
/// When `check` fails, the vault cannot be read, the lock cannot be taken, or the file exists or cannot
/// be written.
pub(in crate::vault) fn write_unless(
    vault: &Path,
    note: &NewNote,
    check: impl FnOnce(&[Note]) -> Result<(), Error>,
) -> Result<PathBuf, Error> {
    let _lock = lock(vault)?;
    let notes = read_all(vault)?;
    check(&notes)?;
    let id = id(highest_id(vault, &notes)? + 1);
    let slug = slug(note.title);
    let file_name = if slug.is_empty() {
        format!("{id}.md")
    } else {
        format!("{id}-{slug}.md")
    };
    let relative = PathBuf::from(format!("notes/{}/{file_name}", note.scope));
    let unwritable = |error| Error::NoteUnwritable(relative.clone(), error);
    fs::create_dir_all(vault.join("notes").join(note.scope)).map_err(unwritable)?;
    let mut file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(vault.join(&relative))
    {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(Error::NoteExists(relative));
        }
        opened => opened.map_err(unwritable)?,
    };
    file.write_all(note.text(&id).as_bytes())
        .map_err(unwritable)?;
    Ok(relative)
}

fn slug(title: &str) -> String {
    let folded = deunicode::deunicode(title).to_lowercase();
    let words: Vec<&str> = folded
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.join("-").chars().take(60).collect()
}

fn lock(vault: &Path) -> Result<File, Error> {
    let name = "tightship-new.lock";
    let path = match git::run(vault, &["rev-parse", "--git-path", name]) {
        Ok(path) => vault.join(path.trim()),
        // A vault that is not a git repository yet still needs the lock, as a hidden file at its root.
        Err(_) => vault.join(format!(".{name}")),
    };
    let unwritable = |error| Error::NoteUnwritable(path.clone(), error);
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(unwritable)?;
    file.lock().map_err(unwritable)?;
    Ok(file)
}

/// The highest id number among the notes' file names and fields, or 0.
///
/// # Errors
///
/// When the `notes/` folder cannot be read.
pub(in crate::vault) fn highest_id(vault: &Path, notes: &[Note]) -> Result<u64, Error> {
    let files = markdown_files(vault, &vault.join("notes"))?;
    let from_names = files
        .iter()
        .filter_map(|file| file.file_stem())
        .map(|stem| stem.to_string_lossy().into_owned());
    let from_fields = notes.iter().map(|note| note.field("id").to_owned());
    Ok(from_names
        .chain(from_fields)
        .filter_map(|name| {
            name.strip_prefix(ID_PREFIX)?
                .split('-')
                .next()?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0))
}

/// Every note under `notes/` whose front matter parses.
///
/// # Errors
///
/// When a file cannot be read.
pub(in crate::vault) fn read_all(vault: &Path) -> Result<Vec<Note>, Error> {
    let mut notes = Vec::new();
    for (relative, text) in texts(vault)? {
        notes.extend(Note::parse(relative, &text));
    }
    Ok(notes)
}

/// The files whose front matter opens and never closes.
///
/// # Errors
///
/// When a file cannot be read.
pub(in crate::vault) fn unclosed(vault: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    for (relative, text) in texts(vault)? {
        let opens = text
            .lines()
            .next()
            .is_some_and(|line| line.trim_end() == "---");
        if opens && Note::parse(relative.clone(), &text).is_none() {
            files.push(relative);
        }
    }
    Ok(files)
}

/// Rewrites each note's text with the function, writing only the ones it changed.
///
/// # Errors
///
/// When a note cannot be read or written.
pub(in crate::vault) fn rewrite_all(
    vault: &Path,
    rewrite: impl Fn(&Path, &str) -> String,
) -> Result<(), Error> {
    for file in markdown_files(vault, &vault.join("notes"))? {
        let path = vault.join(&file);
        let Some(text) = read_listed(vault, &file)? else {
            continue;
        };
        let rewritten = rewrite(&file, &text);
        if rewritten != text {
            fs::write(&path, rewritten).map_err(|error| Error::NoteUnwritable(file, error))?;
        }
    }
    Ok(())
}

fn texts(vault: &Path) -> Result<Vec<(PathBuf, String)>, Error> {
    let mut texts = Vec::new();
    for relative in markdown_files(vault, &vault.join("notes"))? {
        if let Some(text) = read_listed(vault, &relative)? {
            texts.push((relative, text));
        }
    }
    Ok(texts)
}

// Another session may claim or replace a handoff between the listing and the read, so a file that is gone
// is no longer a note. A link to nowhere is still there, and still an error.
fn read_listed(vault: &Path, relative: &Path) -> Result<Option<String>, Error> {
    let path = vault.join(relative);
    match fs::read_to_string(&path) {
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(&path).is_err() =>
        {
            Ok(None)
        }
        text => text
            .map(Some)
            .map_err(|error| Error::NoteUnreadable(relative.to_path_buf(), error)),
    }
}

/// The `.md` files under the folder, as sorted paths under the vault with `/` between parts.
///
/// # Errors
///
/// When a folder cannot be read.
pub(in crate::vault) fn markdown_files(vault: &Path, folder: &Path) -> Result<Vec<PathBuf>, Error> {
    let mut files = Vec::new();
    collect_markdown(vault, folder, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_markdown(vault: &Path, folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), Error> {
    let unreadable = |error| Error::Unreadable(vault.to_path_buf(), error);
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries.map_err(unreadable)?,
    };
    for entry in entries {
        let entry = entry.map_err(unreadable)?;
        let path = entry.path();
        if entry.file_type().map_err(unreadable)?.is_dir() {
            if entry.file_name() == ".git" {
                continue;
            }
            collect_markdown(vault, &path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            let mut relative = OsString::new();
            for (index, part) in path.strip_prefix(vault).unwrap_or(&path).iter().enumerate() {
                if index > 0 {
                    relative.push("/");
                }
                relative.push(part);
            }
            files.push(PathBuf::from(relative));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_removed_after_the_listing_is_skipped() {
        let vault = tempfile::tempdir().expect("a temporary vault");
        fs::write(vault.path().join("kept.md"), "A fact.").expect("a note is written");

        let read = |file: &str| read_listed(vault.path(), Path::new(file));

        assert_eq!(read("claimed.md").expect("no error"), None);
        assert_eq!(
            read("kept.md").expect("no error").as_deref(),
            Some("A fact.")
        );
    }
}
