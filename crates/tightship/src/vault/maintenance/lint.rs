//! `tightship vault lint`: reports the notes that break the vault's rules.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use jiff::ToSpan;
use jiff::ZonedDateTime;
use jiff::civil::Date;

use super::linted;
use crate::vault::Error;
use crate::vault::notes::note::{self, Note};
use crate::vault::notes::similar;
use crate::vault::notes::store as note_store;
use crate::vault::session::context;

/// A note's body longer than this, in characters, likely holds more than one fact.
const BODY_MAX_CHARS: usize = 2000;
/// Days after its `updated` date a decision or preference is reported for review.
const STALE_DAYS: i64 = 180;

/// Prints each note's problems and each scope whose pinned notes do not fit the session start. With a
/// scope, only that folder's notes and pinned notes are reported; without one, the date is recorded as
/// the vault's last full lint.
///
/// # Errors
///
/// When the vault cannot be read or the date cannot be recorded, or `LintFailed` when anything was
/// reported.
pub(crate) fn run(scope: Option<&str>) -> Result<(), Error> {
    let vault = crate::vault::folder()?;
    let today = ZonedDateTime::now().date();
    let notes = note_store::read_all(&vault)?;
    let stems: HashSet<String> = note_store::markdown_files(&vault, &vault)?
        .iter()
        .filter_map(|file| file.file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .collect();
    let scopes: BTreeSet<String> = notes.iter().map(folder_of).collect();
    let in_scope = |folder: &str| scope.is_none_or(|scope| scope == folder);
    let unclosed: Vec<_> = note_store::unclosed(&vault)?
        .into_iter()
        .filter(|file| in_scope(&folder_name(file)))
        .collect();
    for file in &unclosed {
        println!(
            "{}\n  - front matter does not close with ---",
            file.display()
        );
    }
    let alike = alike_pairs(&notes);
    let mut first_with_id: HashMap<&str, &Note> = HashMap::new();
    let mut with_problems = unclosed.len();
    let mut checked = unclosed.len();
    for note in &notes {
        let id = note.field("id");
        let earlier = first_with_id.get(id).copied();
        if !id.is_empty() {
            first_with_id.entry(id).or_insert(note);
        }
        if !in_scope(&folder_of(note)) {
            continue;
        }
        checked += 1;
        let mut found = problems(note, earlier, &stems);
        found.extend(fact_problems(note, today, &scopes));
        if let Some(other) = alike.get(note.path.as_path()) {
            found.push(format!(
                "title alike to {} — merge the two, or link them when they hold two facts",
                other.path.display()
            ));
        }
        if found.is_empty() {
            continue;
        }
        with_problems += 1;
        println!("{}", note.path.display());
        for problem in found {
            println!("  - {problem}");
        }
    }
    let mut over = 0;
    for listed in scopes.iter().filter(|listed| in_scope(listed)) {
        let (_, cut) = context::render(&vault, listed, &notes);
        if cut > 0 {
            over += 1;
            println!(
                "scope `{listed}`: {cut} pinned notes do not fit the session start — unpin them, move them to the repo, or delete them"
            );
        }
    }
    println!(
        "{checked} notes, {with_problems} with problems, {over} scopes over the session start"
    );
    if scope.is_none() {
        linted::record(&vault, today)?;
    }
    if with_problems > 0 || over > 0 {
        return Err(Error::LintFailed);
    }
    Ok(())
}

/// For each note whose title is alike to an earlier one in the same folder, that earlier note.
fn alike_pairs(notes: &[Note]) -> HashMap<&Path, &Note> {
    let titles: Vec<_> = notes
        .iter()
        .map(|note| (folder_of(note), similar::trigrams(&note.title())))
        .collect();
    let mut alike = HashMap::new();
    for (later, (folder, trigrams)) in titles.iter().enumerate() {
        let earlier = titles[..later].iter().position(|(other_folder, other)| {
            other_folder == folder && similar::jaccard(trigrams, other) >= similar::LINT_THRESHOLD
        });
        if let Some(earlier) = earlier {
            alike.insert(notes[later].path.as_path(), &notes[earlier]);
        }
    }
    alike
}

/// What makes a note hold more than one fact, a fact past review, or a project's fact in `all`.
fn fact_problems(note: &Note, today: Date, scopes: &BTreeSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    let length = note.body.chars().count();
    // A handoff holds a whole session on purpose, one per scope, so its size cannot be split away.
    if length > BODY_MAX_CHARS && note.field("type") != "handoff" {
        found.push(format!(
            "body of {length} characters likely holds more than one fact — split it, one fact per note"
        ));
    }
    if ["decision", "preference"].contains(&note.field("type"))
        && let Some(updated) = note.updated()
        && updated.saturating_add(STALE_DAYS.days()) < today
    {
        found.push(format!(
            "not revised since {updated} — check it still holds, then rewrite it with a new `updated` or delete it"
        ));
    }
    if folder_of(note) == "all" {
        let named: Vec<&String> = scopes
            .iter()
            .filter(|name| *name != "all" && names(&note.body, name))
            .collect();
        if let [project] = named[..] {
            found.push(format!(
                "in `all` but names only `{project}` — move it to that scope when it holds only there"
            ));
        }
    }
    found
}

/// Whether the text names the scope as a whole word, case ignored.
fn names(text: &str, scope: &str) -> bool {
    let text = text.to_lowercase();
    let scope = scope.to_lowercase();
    let is_word = |character: char| character.is_alphanumeric() || matches!(character, '-' | '_');
    text.match_indices(&scope).any(|(start, found)| {
        let before = text[..start].chars().next_back();
        let after = text[start + found.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

fn problems(note: &Note, earlier: Option<&Note>, stems: &HashSet<String>) -> Vec<String> {
    let mut found = field_problems(note);
    found.extend(id_problems(note, earlier));
    let project = note.field("project");
    let folder = folder_of(note);
    if !project.is_empty() && project != folder {
        found.push(format!(
            "project `{project}` disagrees with folder `{folder}`"
        ));
    }
    let why = note.field("why");
    if !why.is_empty() && why.split_whitespace().count() < note::WHY_MIN_WORDS {
        found.push("why names a topic instead of stating what ignoring it costs".to_owned());
    }
    for target in links(&outside_code(&note.body)) {
        if !stems.contains(target) {
            found.push(format!("[[{target}]] points at no note"));
        }
    }
    if let Some((_, pinned)) = note.fields.iter().find(|(key, _)| key == "pinned")
        && pinned != "true"
    {
        found.push(format!("pinned `{pinned}` is neither `true` nor absent"));
    }
    found
}

fn field_problems(note: &Note) -> Vec<String> {
    let mut found = Vec::new();
    for field in [
        "id", "type", "project", "why", "source", "created", "updated",
    ] {
        if note.field(field).is_empty() {
            found.push(format!("missing `{field}`"));
        }
    }
    let updated = note.field("updated");
    if !updated.is_empty() && note.updated().is_none() {
        found.push(format!("updated `{updated}` is not a date as YYYY-MM-DD"));
    }
    let kind = note.field("type");
    if !kind.is_empty() && !note::TYPES.contains(&kind) && kind != note::HANDOFF_TYPE {
        found.push(format!(
            "type `{kind}` is not one of project, gotcha, decision, preference, handoff"
        ));
    }
    let source = note.field("source");
    if !source.is_empty() && !note::SOURCES.contains(&source) {
        found.push(format!(
            "source `{source}` is not one of user, session, repo"
        ));
    }
    found
}

fn id_problems(note: &Note, earlier: Option<&Note>) -> Vec<String> {
    let mut found = Vec::new();
    let id = note.field("id");
    if !id.is_empty() && !note::is_valid_id(id) {
        found.push(format!("id `{id}` is not mem- and four or more digits"));
    }
    if let Some(earlier) = earlier {
        let file_name = earlier
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        found.push(format!("id `{id}` already used by {file_name}"));
    }
    found
}

fn folder_of(note: &Note) -> String {
    folder_name(&note.path)
}

fn folder_name(path: &Path) -> String {
    let folder = path.parent().and_then(|parent| parent.file_name());
    folder.unwrap_or_default().to_string_lossy().into_owned()
}

fn outside_code(body: &str) -> String {
    let mut kept = String::new();
    let mut rest = body;
    while let Some(start) = rest.find('`') {
        kept += &rest[..start];
        let fence = if rest[start..].starts_with("```") {
            "```"
        } else {
            "`"
        };
        let after = &rest[start + fence.len()..];
        rest = match after.find(fence) {
            Some(end) => &after[end + fence.len()..],
            None => after,
        };
    }
    kept + rest
}

fn links(text: &str) -> Vec<&str> {
    text.split("[[")
        .skip(1)
        .filter_map(|piece| piece.split_once("]]"))
        .filter_map(|(inside, _)| inside.split(['|', '#']).next())
        .map(str::trim)
        .collect()
}
