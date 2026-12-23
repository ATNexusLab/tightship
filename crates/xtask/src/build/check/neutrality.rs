//! Checks that only a harness's own folder names it, its paths, or its tools.

use std::fs;
use std::io;
use std::path::Path;

use crate::build::check::content::Content;
use crate::build::check::overrides::Override;
use crate::build::check::words::is_part_of_a_word;
use crate::build::harness::Harness;
use crate::diagnostics::{Diagnostic, with_path};
use crate::files::{self, slash_path};

/// Reports each line of `plugin/content/` that names a harness.
pub fn check(content: &Content, harnesses: &[Harness], diagnostics: &mut Vec<Diagnostic>) {
    for file in &content.files {
        let text = String::from_utf8_lossy(&file.bytes);
        report_harness_terms(&file.path, &text, harnesses, diagnostics, |harness| {
            format!(
                "use a {{{{capability:…}}}} token defined in plugin/harnesses/{harness}/harness.toml"
            )
        });
    }
}

/// Reports each line of a harness's overrides that names another harness.
pub fn check_overrides(
    overrides: &[Override],
    own: &Harness,
    harnesses: &[Harness],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for file in overrides {
        for (index, line) in file.text.split('\n').enumerate() {
            let allowed = matches(line, own);
            for harness in harnesses.iter().filter(|other| other.name != own.name) {
                let foreign = matches(line, harness).into_iter().filter(|found| {
                    !allowed
                        .iter()
                        .any(|own| own.0 <= found.0 && found.1 <= own.1)
                });
                for (_, _, term) in foreign {
                    let message = format!(
                        "\"{term}\" belongs to {}; an override names only its own harness",
                        harness.name
                    );
                    diagnostics.push(Diagnostic::at_line(&file.path, index + 1, message));
                }
            }
        }
    }
}

/// Reports each line of `crates/tightship/src/` that names a harness.
///
/// # Errors
///
/// When a source file cannot be read.
pub fn check_binary_sources(
    root: &Path,
    harnesses: &[Harness],
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<()> {
    let sources = root.join("crates/tightship/src");
    if !sources.is_dir() {
        return Ok(());
    }
    for file in files::files_under(&sources)? {
        let text = fs::read_to_string(&file).map_err(with_path(&file))?;
        let relative = file.strip_prefix(root).map_err(io::Error::other)?;
        let path = slash_path(relative);
        report_harness_terms(&path, &text, harnesses, diagnostics, |harness| {
            format!("move it to plugin/harnesses/{harness}/ and pass it in through the launcher")
        });
    }
    Ok(())
}

fn report_harness_terms(
    path: &str,
    text: &str,
    harnesses: &[Harness],
    diagnostics: &mut Vec<Diagnostic>,
    remedy: impl Fn(&str) -> String,
) {
    for (index, line) in text.split('\n').enumerate() {
        for harness in harnesses {
            for (_, _, term) in matches(line, harness) {
                let message = format!(
                    "\"{term}\" belongs to {harness}; {remedy}",
                    harness = harness.name,
                    remedy = remedy(&harness.name)
                );
                diagnostics.push(Diagnostic::at_line(path, index + 1, message));
            }
        }
    }
}

/// The terms of a harness in a line, with where each starts and ends, without one inside a longer one.
fn matches<'harness>(line: &str, harness: &'harness Harness) -> Vec<(usize, usize, &'harness str)> {
    let matches: Vec<(usize, usize, &str)> = harness
        .neutrality
        .terms()
        .flat_map(|term| {
            line.match_indices(term)
                .filter(|(start, _)| !is_part_of_a_word(line, *start, term))
                .map(move |(start, _)| (start, start + term.len(), term))
        })
        .collect();
    matches
        .iter()
        .filter(|(start, end, _)| {
            !matches.iter().any(|(other_start, other_end, _)| {
                other_start <= start && end <= other_end && other_end - other_start > end - start
            })
        })
        .copied()
        .collect()
}
