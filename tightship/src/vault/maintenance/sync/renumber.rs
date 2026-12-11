//! Finds colliding IDs and rewrites notes and their links together.

use super::{commit, step};
use crate::{
    vault::Error,
    vault::notes::{
        note::{self, Note},
        store,
    },
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

/// Renumbers local collisions after the remote notes have been integrated.
pub(super) fn apply(vault: &Path, local: &HashSet<PathBuf>) -> Result<(), Error> {
    let notes = store::read_all(vault)?;
    let renames = colliding(&notes, local, store::highest_id(vault, &notes)?);
    if !renames.is_empty() {
        println!("> Renumbering colliding ids");
        renumber(vault, &renames)?;
    }
    Ok(())
}

fn colliding<'notes>(
    notes: &'notes [Note],
    local: &HashSet<PathBuf>,
    mut highest: u64,
) -> Vec<(&'notes Note, String)> {
    let mut taken: HashSet<&str> = notes
        .iter()
        .filter(|note| !local.contains(&note.path))
        .map(|note| note.field("id"))
        .collect();
    notes
        .iter()
        .filter(|note| local.contains(&note.path) && !note.field("id").is_empty())
        .filter(|note| !taken.insert(note.field("id")))
        .map(|note| {
            highest += 1;
            (note, note::id(highest))
        })
        .collect()
}

fn renumber(vault: &Path, renames: &[(&Note, String)]) -> Result<(), Error> {
    let mut links = Vec::new();
    let mut renamed = Vec::new();
    for (note, new_id) in renames {
        let old_id = note.field("id");
        let old_stem = note.stem();
        let slug = old_stem
            .strip_prefix(old_id)
            .and_then(|rest| rest.strip_prefix('-'))
            .unwrap_or(&old_stem);
        let new_stem = format!("{new_id}-{slug}");
        let folder = note.path.parent().unwrap_or(Path::new(""));
        let new_path = PathBuf::from(format!("{}/{new_stem}.md", folder.display()));
        let from = note.path.to_string_lossy();
        let to = new_path.to_string_lossy();
        step(vault, "mv", &["mv", &from, &to])?;
        println!("{old_id} → {new_id} {}", new_path.display());
        links.push((old_stem.clone(), new_stem));
        renamed.push((new_path, old_id, new_id.as_str()));
    }
    store::rewrite_all(vault, |file, text| {
        let mut rewritten = match renamed.iter().find(|(new_path, _, _)| new_path == file) {
            Some((_, old_id, new_id)) => with_id(text, old_id, new_id),
            None => text.to_owned(),
        };
        for (old_stem, new_stem) in &links {
            for end in ["]]", "|", "#"] {
                rewritten =
                    rewritten.replace(&format!("[[{old_stem}{end}"), &format!("[[{new_stem}{end}"));
            }
        }
        rewritten
    })?;
    commit(vault, &["-A", "notes"], "vault: renumber colliding notes")
}

fn with_id(text: &str, old_id: &str, new_id: &str) -> String {
    let mut replaced = false;
    text.split_inclusive('\n')
        .map(|line| match line.split_once(':') {
            Some((key, value)) if !replaced && key.trim() == "id" && value.trim() == old_id => {
                replaced = true;
                format!("id: {new_id}\n")
            }
            _ => line.to_owned(),
        })
        .collect()
}
