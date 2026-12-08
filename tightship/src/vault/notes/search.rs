//! `tightship vault search`: the notes that match the terms, best first.

use std::cmp::Reverse;

use crate::vault::Error;
use crate::vault::notes::note::Note;
use crate::vault::notes::store as note_store;
use crate::vault::scope;

/// Prints up to ten matching notes of the scope, or of every scope.
///
/// # Errors
///
/// When no term is given or the vault cannot be read.
pub(crate) fn run(terms: &[String], everywhere: bool) -> Result<(), Error> {
    let terms: Vec<&str> = terms
        .iter()
        .map(|term| term.trim())
        .filter(|term| !term.is_empty())
        .collect();
    if terms.is_empty() {
        return Err(Error::SearchNoTerm);
    }
    let vault = crate::vault::folder()?;
    let notes = note_store::read_all(&vault)?;
    let scope = scope::scope(&vault)?;
    let found = rank(&scope, &notes, &terms, everywhere);
    if found.is_empty() {
        let hint = if everywhere {
            ""
        } else {
            ", or add --everywhere for the other scopes"
        };
        println!(
            "no note matches {} — try other terms{hint}",
            terms.join(" · ")
        );
        return Ok(());
    }
    let shown = found.len().min(10);
    println!(
        "{shown} of {} matching notes, paths under `{}/`:",
        found.len(),
        vault.display()
    );
    for note in &found[..shown] {
        println!("- {} — {}", note.path.display(), note.field("why"));
    }
    Ok(())
}

fn rank<'notes>(
    scope: &str,
    notes: &'notes [Note],
    terms: &[&str],
    everywhere: bool,
) -> Vec<&'notes Note> {
    let fold = |text: &str| {
        text.to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let terms: Vec<String> = terms.iter().map(|term| fold(term)).collect();
    let mut matches: Vec<_> = notes
        .iter()
        .filter(|note| everywhere || note.is_in_reach(scope))
        .filter_map(|note| {
            let texts = [note.field("why"), note.field("tags"), &note.body].map(fold);
            let mut matched = 0;
            let mut occurrences = 0;
            for term in &terms {
                let count: usize = texts.iter().map(|text| text.matches(term).count()).sum();
                matched += usize::from(count > 0);
                occurrences += count;
            }
            let reach = match note.field("project") {
                project if project == scope => 0,
                "all" => 1,
                _ => 2,
            };
            (matched > 0).then(|| {
                let order = (
                    reach,
                    Reverse(matched),
                    Reverse(occurrences),
                    note.id_order(),
                );
                (order, note)
            })
        })
        .collect();
    matches.sort_by_key(|(order, _)| *order);
    matches.into_iter().map(|(_, note)| note).collect()
}
