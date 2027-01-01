//! `tightship vault handoff`: leaves the session's work as a note for the next one, or takes it.

use std::fs;
use std::io;
use std::path::PathBuf;

use clap::Subcommand;
use jiff::ZonedDateTime;

use crate::vault::Error;
use crate::vault::notes::note::{self, NewNote, Note};
use crate::vault::notes::store as note_store;
use crate::vault::scope;

/// The handoff subcommands.
#[derive(Subcommand)]
pub(crate) enum Command {
    Release {
        #[arg(long)]
        title: String,
    },
    Claim,
}

/// Releases or claims a handoff.
///
/// # Errors
///
/// When the title or body is invalid, or the vault cannot be read or written.
pub(crate) fn run(command: &Command) -> Result<(), Error> {
    match command {
        Command::Release { title } => release(title),
        Command::Claim => claim(),
    }
}

/// The handoffs of the scope, the most recently updated first.
pub(in crate::vault) fn in_scope<'notes>(notes: &'notes [Note], scope: &str) -> Vec<&'notes Note> {
    let mut handoffs: Vec<&Note> = notes
        .iter()
        .filter(|note| note.field("type") == note::HANDOFF_TYPE && note.field("project") == scope)
        .collect();
    handoffs.sort_by(|first, second| {
        (second.field("updated"), second.id_order())
            .cmp(&(first.field("updated"), first.id_order()))
    });
    handoffs
}

/// The heading a handoff is shown under.
pub(in crate::vault) fn heading(handoff: &Note, scope: &str) -> String {
    format!(
        "Handoff — {scope} · {} · {}",
        handoff.field("id"),
        handoff.age()
    )
}

/// The `##` section headings every handoff body must hold.
pub(in crate::vault) const REQUIRED_SECTIONS: [&str; 7] = [
    "## Goal & plan",
    "## Done & verified",
    "## Decisions & constraints",
    "## Context & dead ends",
    "## Next steps",
    "## Open questions & risks",
    "## Repo & environment state",
];

/// The section headings a handoff body needs and does not have as a line.
pub(in crate::vault) fn missing_sections(body: &str) -> Vec<&'static str> {
    REQUIRED_SECTIONS
        .into_iter()
        .filter(|section| !body.lines().any(|line| line.trim_end() == *section))
        .collect()
}

fn release(title: &str) -> Result<(), Error> {
    let title = note::title(title)?;
    let body = note_store::read_body()?;
    let missing = missing_sections(&body);
    if !missing.is_empty() {
        return Err(Error::HandoffBodyIncomplete(missing));
    }

    let vault = crate::vault::folder()?;
    let scope = scope::scope(&vault)?;
    let mut earlier: Vec<PathBuf> = Vec::new();
    let today = ZonedDateTime::now().date().to_string();
    // The earlier handoffs are read under the write lock, so that a release running at the same time
    // is one of them and two releases leave one handoff.
    let written = note_store::write_unless(
        &vault,
        &NewNote {
            scope: &scope,
            kind: note::HANDOFF_TYPE,
            title: &title,
            why: "without it the next session starts blind on work already in flight",
            tags: Vec::new(),
            pinned: false,
            source: "session",
            created: today.clone(),
            updated: today,
            body: &body,
        },
        |notes| {
            earlier = in_scope(notes, &scope)
                .into_iter()
                .map(|handoff| handoff.path.clone())
                .collect();
            earlier.sort();
            Ok(())
        },
    )?;
    println!("{}", written.display());
    for path in earlier {
        // A release that ran at the same time may have removed it already.
        match fs::remove_file(vault.join(&path)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(Error::NoteUnremovable(path, error)),
            Ok(()) => println!("replaced {}", path.display()),
        }
    }
    Ok(())
}

fn claim() -> Result<(), Error> {
    let vault = crate::vault::folder()?;
    let scope = scope::scope(&vault)?;
    let notes = note_store::read_all(&vault)?;
    let mut claimed = 0;
    for handoff in in_scope(&notes, &scope) {
        let path = vault.join(&handoff.path);
        let claimed_path = path.with_extension(format!("claimed-{}", std::process::id()));
        match fs::rename(&path, &claimed_path) {
            Err(_) if !path.exists() => continue,
            Err(error) => return Err(Error::NoteUnremovable(handoff.path.clone(), error)),
            Ok(()) => {}
        }
        match fs::remove_file(&claimed_path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(Error::NoteUnremovable(handoff.path.clone(), error)),
            Ok(()) => {}
        }
        if claimed > 0 {
            println!();
        }
        println!("# {}\n\n{}", heading(handoff, &scope), handoff.body);
        claimed += 1;
    }
    if claimed == 0 {
        println!("no handoff for {scope}");
    }
    Ok(())
}
