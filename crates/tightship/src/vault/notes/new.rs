//! `tightship vault new`: writes a note from its fields and the body on stdin.

use std::path::{Component, Path, PathBuf};

use clap::Args;
use jiff::ZonedDateTime;
use jiff::civil::Date;

use crate::vault::Error;
use crate::vault::notes::note::{self, NewNote};
use crate::vault::notes::similar;
use crate::vault::notes::store as note_store;
use crate::vault::scope;

/// The fields of a new note, as the command line gives them.
#[derive(Args)]
pub(crate) struct Arguments {
    #[arg(long)]
    scope: Option<String>,
    #[arg(long = "type")]
    kind: String,
    #[arg(long)]
    title: String,
    #[arg(long)]
    why: String,
    #[arg(long)]
    source: String,
    #[arg(long)]
    tags: Option<String>,
    #[arg(long)]
    pin: bool,
    #[arg(long)]
    created: Option<String>,
    /// Write the note even when one alike exists, because it holds another fact.
    #[arg(long)]
    distinct: bool,
}

/// Validates the fields, writes the note under its scope, and prints its path. Without `--distinct`, a
/// note in reach whose title is alike stops it before anything is written.
///
/// # Errors
///
/// When a field or the body is invalid, a note alike exists, or the vault cannot be read or written.
pub(crate) fn run(arguments: &Arguments) -> Result<(), Error> {
    if let Some(scope) = &arguments.scope {
        validate_scope(scope)?;
    }
    if !note::TYPES.contains(&arguments.kind.as_str()) {
        return Err(Error::NoteTypeInvalid);
    }
    let title = note::title(&arguments.title)?;
    let why = note::one_line(&arguments.why);
    let why_words = why.split_whitespace().count();
    if why_words < note::WHY_MIN_WORDS {
        return Err(Error::NoteWhyShort(why_words));
    }
    if !note::SOURCES.contains(&arguments.source.as_str()) {
        return Err(Error::NoteSourceInvalid);
    }
    let tags: Vec<String> = arguments
        .tags
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(note::one_line)
        .filter(|tag| !tag.is_empty())
        .collect();
    let today = ZonedDateTime::now().date().to_string();
    let created = match &arguments.created {
        None => today.clone(),
        Some(text) => parse_created(text)?,
    };
    let body = note_store::read_body()?;

    let vault = crate::vault::folder()?;
    let scope = match &arguments.scope {
        Some(scope) => scope::normalize(scope),
        None => scope::scope(&vault)?,
    };
    let note = NewNote {
        scope: &scope,
        kind: &arguments.kind,
        title: &title,
        why: &why,
        tags: tags.iter().map(String::as_str).collect(),
        pinned: arguments.pin,
        source: &arguments.source,
        created,
        updated: today,
        body: &body,
    };
    // The check runs under the write lock, so that sessions saving the same fact at once write it once.
    let relative = note_store::write_unless(&vault, &note, |notes| {
        if arguments.distinct {
            return Ok(());
        }
        let alike: Vec<(PathBuf, String)> =
            similar::to_title(&title, &scope, notes, similar::NEW_THRESHOLD)
                .into_iter()
                .take(3)
                .map(|note| (note.path.clone(), note.field("why").to_owned()))
                .collect();
        if alike.is_empty() {
            Ok(())
        } else {
            Err(Error::NoteAlike(alike))
        }
    })?;
    println!("{}", relative.display());
    Ok(())
}

fn validate_scope(scope: &str) -> Result<(), Error> {
    let scope_length = scope.chars().count();
    let components: Vec<Component> = Path::new(scope).components().collect();
    let is_one_folder = matches!(components[..], [Component::Normal(_)]);
    if !(1..=100).contains(&scope_length)
        || scope.contains(['/', '\\'])
        || scope.starts_with('.')
        || scope.contains(char::is_control)
        || !is_one_folder
    {
        return Err(Error::NoteScopeInvalid);
    }
    Ok(())
}

fn parse_created(text: &str) -> Result<String, Error> {
    text.parse::<Date>()
        .ok()
        .map(|date| date.to_string())
        .filter(|date| date == text)
        .ok_or(Error::NoteCreatedInvalid)
}
