//! Checks documentation paths, command names, and references to code symbols.

use std::collections::{HashMap, HashSet};

use crate::failure::Failure;

use super::super::{Doc, Repository, glob, markdown::Parsed};
use super::links::resolve;
use super::{Finding, found};

/// What a file of code names, read once and shared by every doc that reads it.
pub(super) struct Known {
    identifiers: HashSet<String>,
    words: HashSet<String>,
}

/// A reference to a path the repository may no longer hold, kept until the ignore rules are read.
pub(super) struct PathReference {
    pub(super) finding: Finding,
    pub(super) path: String,
}

/// What every doc's references are checked against: the repository and the text of its code.
pub(super) struct Context<'a> {
    pub(super) repository: &'a Repository,
    pub(super) corpus: &'a str,
}

/// The text of every file outside the docs, which a path a doc names must still appear in or be.
pub(super) fn corpus(repository: &Repository) -> Result<String, Failure> {
    let mut corpus = String::new();
    for file in &repository.files {
        if super::super::FOLDERS
            .iter()
            .any(|folder| file.starts_with(folder))
        {
            continue;
        }
        let text = repository.read(file)?;
        // A binary file names no path a reader follows, and its bytes would only slow the search.
        if !text.contains('\0') {
            corpus.push_str(&text);
            corpus.push('\n');
        }
    }
    Ok(corpus)
}

/// Checks each code span of a doc: a path against the repository, a command against the code of the
/// program it runs, and a symbol against the code the doc covers.
pub(super) fn references(
    context: &Context<'_>,
    doc: &Doc,
    parsed: &Parsed,
    known: &mut HashMap<String, Known>,
    findings: &mut Vec<Finding>,
    paths: &mut Vec<PathReference>,
) -> Result<(), Failure> {
    let repository = context.repository;
    let anchors: HashSet<&str> = doc
        .covers
        .iter()
        .filter_map(|cover| cover.pattern.split('/').next())
        .collect();
    let covered = repository.covered(&doc.covers);
    let programs: Vec<&str> = repository
        .files
        .iter()
        .map(String::as_str)
        .filter(|file| {
            file.split_once('/')
                .is_some_and(|(top, _)| anchors.contains(top))
        })
        .collect();
    for file in covered.iter().chain(&programs) {
        if !known.contains_key(*file) {
            known.insert((*file).to_owned(), read_known(repository, file)?);
        }
    }
    let sources: Vec<&Known> = covered.iter().map(|file| &known[*file]).collect();
    for span in &parsed.spans {
        let text = span.text.trim();
        if is_path(text) {
            if !path_holds(repository, doc, text, context.corpus) {
                paths.push(PathReference {
                    finding: found(
                        doc,
                        span.line,
                        format!("`{text}` names no file in the repository"),
                    ),
                    path: text.trim_end_matches('/').to_owned(),
                });
            }
        } else if text.contains(char::is_whitespace) {
            if let Some((program, word)) = missing_command_word(text, &anchors, &programs, known) {
                findings.push(found(
                    doc,
                    span.line,
                    format!("`{text}`: `{word}` is in none of the code under `{program}/`"),
                ));
            }
        } else if let Some(name) = identifier(text)
            && !sources
                .iter()
                .any(|source| source.identifiers.contains(name))
        {
            findings.push(found(
                doc,
                span.line,
                format!("`{text}` is in none of the code the doc covers"),
            ));
        }
    }
    Ok(())
}

fn read_known(repository: &Repository, file: &str) -> Result<Known, Failure> {
    let text = repository.read(file)?;
    let identifiers = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .collect();
    let mut words: HashSet<String> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .map(normalize)
        .filter(|word| !word.is_empty())
        .collect();
    for part in file.split(['/', '.']) {
        words.insert(normalize(part));
    }
    Ok(Known { identifiers, words })
}

/// A word as a subcommand compares to its code: lower case, with no `-` or `_`.
fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| *c != '-' && *c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether a code span reads as a path: one token with a `/` or a file extension.
fn is_path(text: &str) -> bool {
    if text.is_empty()
        || text.contains(char::is_whitespace)
        || text.contains("://")
        || text.contains("::")
        || text.starts_with(['~', '/', '-'])
        || text.contains([
            '<', '>', '{', '}', '$', '%', '@', '=', '(', ')', '"', '\'', '|', '\\', ',',
        ])
    {
        return false;
    }
    if text.contains('/') {
        return true;
    }
    let Some((stem, extension)) = text.rsplit_once('.') else {
        return false;
    };
    let extension_reads = extension.len() <= 8
        && extension.starts_with(|c: char| c.is_ascii_lowercase())
        && extension
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    extension_reads && (!stem.is_empty() || text.starts_with('.'))
}

/// Whether the path exists in the repository or under the doc's folder, or the code outside the docs
/// still names it, as it names a file it generates.
fn path_holds(repository: &Repository, doc: &Doc, path: &str, corpus: &str) -> bool {
    let trimmed = path.trim_start_matches("./").trim_end_matches('/');
    let suffix = format!("/{trimmed}");
    let folder = format!("{trimmed}/");
    let inside = format!("/{trimmed}/");
    let from_doc = resolve(&doc.path, trimmed);
    repository.files.iter().any(|file| {
        (trimmed.contains('*') && glob::matches(trimmed, file))
            || file == trimmed
            || file.ends_with(&suffix)
            || file.starts_with(&folder)
            || file.contains(&inside)
            || from_doc.as_deref() == Some(file.as_str())
    }) || corpus.contains(trimmed)
}

/// The program a command runs, when it is the top folder of a path the doc covers, and the first word
/// after it that none of that program's code names.
fn missing_command_word<'a>(
    text: &'a str,
    anchors: &HashSet<&str>,
    programs: &[&str],
    known: &HashMap<String, Known>,
) -> Option<(&'a str, String)> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let start = tokens
        .iter()
        .take(2)
        .position(|token| anchors.contains(token))?;
    let program = tokens[start];
    let folder = format!("{program}/");
    let sources: Vec<&Known> = programs
        .iter()
        .filter(|file| file.starts_with(&folder))
        .map(|file| &known[*file])
        .collect();
    for token in &tokens[start + 1..] {
        let plain = token.replace('\\', "");
        let reads = !plain.is_empty()
            && plain
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '|');
        if !reads || plain.starts_with('-') {
            break;
        }
        for alternative in plain.split('|') {
            let word = normalize(alternative);
            if !word.is_empty() && !sources.iter().any(|source| source.words.contains(&word)) {
                return Some((program, alternative.to_owned()));
            }
        }
    }
    None
}

/// The name a code span gives a symbol, when it reads as one: `snake_case`, `CamelCase`, or `a::b`.
fn identifier(text: &str) -> Option<&str> {
    let text = text.strip_suffix("()").unwrap_or(text);
    let name = text.rsplit("::").next()?;
    let reads = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    if name.len() < 3 || !text.split("::").all(reads) {
        return None;
    }
    let camel = name
        .as_bytes()
        .windows(2)
        .any(|pair| pair[0].is_ascii_lowercase() && pair[1].is_ascii_uppercase());
    let symbol = text.contains("::") || camel || name.trim_matches('_').contains('_');
    symbol.then_some(name)
}

#[cfg(test)]
mod tests {
    use super::{identifier, is_path};

    #[test]
    fn reads_paths_and_symbols() {
        assert!(is_path("tightship/src/docs.rs"));
        assert!(is_path("Cargo.toml"));
        assert!(is_path(".env"));
        assert!(!is_path("1.2.3"));
        assert!(!is_path("${TIGHTSHIP_DATA}/options.toml"));
        assert_eq!(
            identifier("Failure::DocsCheckFailed"),
            Some("DocsCheckFailed")
        );
        assert_eq!(identifier("repository_root()"), Some("repository_root"));
        assert_eq!(identifier("injectSteps"), Some("injectSteps"));
        assert_eq!(identifier("vault"), None);
        assert_eq!(identifier("COLUMNS"), None);
    }
}
