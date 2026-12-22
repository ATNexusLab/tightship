//! Checks documentation paths, command names, and references to code symbols.

use std::collections::{BTreeSet, HashMap, HashSet, hash_map::Entry};

use super::super::{
    Error,
    markdown::Parsed,
    repository::{DOCS, Doc, Repository},
};
use super::links::resolve;
use super::{Finding, found};

/// What a file of code names, read once and shared by every doc that reads it.
struct Known {
    identifiers: HashSet<String>,
    words: HashSet<String>,
}

/// A reference to a path the repository may no longer hold, kept until the ignore rules are read.
pub(super) struct PathReference {
    pub(super) finding: Finding,
    pub(super) path: String,
}

/// Findings ready to report and paths to check against the repository's ignore rules.
#[derive(Default)]
pub(super) struct ReferenceFindings {
    pub(super) findings: Vec<Finding>,
    pub(super) paths: Vec<PathReference>,
}

/// Shares the file contents and indexed names used to check references across documents.
pub(super) struct ReferenceCheck<'a> {
    repository: &'a Repository,
    corpus: String,
    known: HashMap<&'a str, Known>,
}

impl<'a> ReferenceCheck<'a> {
    /// Loads the repository text when any doc declares coverage.
    ///
    /// # Errors
    ///
    /// When a repository file cannot be read.
    pub(super) fn new(repository: &'a Repository, docs: &[Doc]) -> Result<Self, Error> {
        let corpus = if docs.iter().any(|doc| !doc.covers.is_empty()) {
            read_corpus(repository)?
        } else {
            String::new()
        };
        Ok(Self {
            repository,
            corpus,
            known: HashMap::new(),
        })
    }

    /// Checks paths against the repository, commands against their program, and symbols against
    /// the code the doc covers.
    ///
    /// # Errors
    ///
    /// When a covered file or a program source cannot be read.
    pub(super) fn check(
        &mut self,
        doc: &Doc,
        parsed: &Parsed,
        covered: &[&'a str],
    ) -> Result<ReferenceFindings, Error> {
        let programs: BTreeSet<&str> = doc
            .covers
            .iter()
            .flat_map(|cover| program_folders(&cover.pattern))
            .collect();
        let program_files: Vec<&str> = self
            .repository
            .files
            .iter()
            .map(String::as_str)
            .filter(|file| programs.iter().any(|folder| inside_folder(file, folder)))
            .collect();
        for &file in covered.iter().chain(&program_files) {
            if let Entry::Vacant(entry) = self.known.entry(file) {
                entry.insert(read_known(self.repository, file)?);
            }
        }
        let sources: Vec<&Known> = covered.iter().map(|file| &self.known[file]).collect();
        let mut result = ReferenceFindings::default();
        for span in &parsed.spans {
            let text = span.text.trim();
            if is_path(text) {
                if !path_holds(self.repository, doc, text, &self.corpus) {
                    result.paths.push(PathReference {
                        finding: found(
                            doc,
                            span.line,
                            format!("`{text}` names no file in the repository"),
                        ),
                        path: text.trim_end_matches('/').to_owned(),
                    });
                }
            } else if text.contains(char::is_whitespace) {
                if let Some((folder, word)) =
                    missing_command_word(text, &programs, &program_files, &self.known)
                {
                    result.findings.push(found(
                        doc,
                        span.line,
                        format!("`{text}`: `{word}` is in none of the code under `{folder}/`"),
                    ));
                }
            } else if let Some(name) = identifier(text)
                && !sources
                    .iter()
                    .any(|source| source.identifiers.contains(name))
            {
                result.findings.push(found(
                    doc,
                    span.line,
                    format!("`{text}` is in none of the code the doc covers"),
                ));
            }
        }
        Ok(result)
    }
}

/// Text outside the docs that can name paths generated at build time.
fn read_corpus(repository: &Repository) -> Result<String, Error> {
    let mut corpus = String::new();
    for file in &repository.files {
        if file.starts_with(DOCS) {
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

fn read_known(repository: &Repository, file: &str) -> Result<Known, Error> {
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
        (trimmed.contains('*') && super::super::coverage::glob::matches(trimmed, file))
            || file == trimmed
            || file.ends_with(&suffix)
            || file.starts_with(&folder)
            || file.contains(&inside)
            || from_doc.as_deref() == Some(file.as_str())
    }) || corpus.contains(trimmed)
}

/// The folders a covered path can keep a program in: its top folder and, for a workspace that groups its
/// packages as in `crates/<program>/`, the one below. Below a top `src` are modules, not programs.
fn program_folders(pattern: &str) -> impl Iterator<Item = &str> {
    let mut ends = pattern.match_indices('/').map(|(end, _)| end);
    let top = ends.next().map_or(pattern, |end| &pattern[..end]);
    let below = ends
        .next()
        .filter(|_| top != "src")
        .map(|end| &pattern[..end]);
    std::iter::once(top).chain(below)
}

fn inside_folder(file: &str, folder: &str) -> bool {
    file.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// The folder of the program a command runs, when the doc covers it, and the first word after the program
/// that none of its code names.
fn missing_command_word<'a>(
    text: &str,
    programs: &BTreeSet<&'a str>,
    program_files: &[&str],
    known: &HashMap<&str, Known>,
) -> Option<(&'a str, String)> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let (start, folders) = tokens.iter().take(2).enumerate().find_map(|(at, token)| {
        let folders: Vec<&'a str> = programs
            .iter()
            .copied()
            .filter(|folder| folder.rsplit('/').next() == Some(*token))
            .collect();
        (!folders.is_empty()).then_some((at, folders))
    })?;
    let sources: Vec<&Known> = program_files
        .iter()
        .filter(|file| folders.iter().any(|folder| inside_folder(file, folder)))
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
                return Some((folders[0], alternative.to_owned()));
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
        assert!(is_path("crates/tightship/src/docs.rs"));
        assert!(is_path("Cargo.toml"));
        assert!(is_path(".env"));
        assert!(!is_path("1.2.3"));
        assert!(!is_path("${TIGHTSHIP_DATA}/options.toml"));
        assert_eq!(identifier("Error::GitFailed"), Some("GitFailed"));
        assert_eq!(identifier("repository_root()"), Some("repository_root"));
        assert_eq!(identifier("injectSteps"), Some("injectSteps"));
        assert_eq!(identifier("vault"), None);
        assert_eq!(identifier("COLUMNS"), None);
    }
}
