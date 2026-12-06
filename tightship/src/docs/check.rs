//! `tightship docs check`: reports where the docs drifted from the repository.

mod links;
mod references;

use std::collections::{HashMap, HashSet};

use self::links::check_link;
use self::references::{Context, Known, corpus, references};

use super::markdown::{self, Parsed};
use super::{Doc, Repository, glob};
use crate::failure::Failure;

const MARKERS: [&str; 3] = ["TODO", "FIXME", "TBD"];

/// One problem a doc has, on one line.
struct Finding {
    path: String,
    line: usize,
    problem: String,
}

/// Prints every finding with its doc and line, then a summary.
///
/// # Errors
///
/// When the repository or a doc cannot be read, or `DocsCheckFailed` when anything was reported.
pub(crate) fn run() -> Result<(), Failure> {
    let repository = Repository::open()?;
    let docs = repository.docs()?;
    let parsed: HashMap<&str, Parsed> = docs
        .iter()
        .map(|doc| {
            (
                doc.path.as_str(),
                markdown::parse(&doc.text, doc.body_start),
            )
        })
        .collect();
    let mut outside: HashMap<String, Parsed> = HashMap::new();
    let mut known: HashMap<String, Known> = HashMap::new();
    let mut findings = Vec::new();
    let mut paths = Vec::new();
    let corpus = if docs.iter().any(|doc| !doc.covers.is_empty()) {
        corpus(&repository)?
    } else {
        String::new()
    };
    for doc in &docs {
        let own = &parsed[doc.path.as_str()];
        for link in &own.links {
            if let Some(problem) = check_link(&repository, doc, &link.text, &parsed, &mut outside)?
            {
                findings.push(found(doc, link.line, problem));
            }
        }
        if doc.path.starts_with("docs/work/") {
            continue;
        }
        markers(doc, own, &mut findings);
        coverage(&repository, doc, &mut findings);
        if !doc.covers.is_empty() {
            let context = Context {
                repository: &repository,
                corpus: &corpus,
            };
            references(&context, doc, own, &mut known, &mut findings, &mut paths)?;
        }
    }
    let candidates: Vec<String> = paths
        .iter()
        .map(|reference| reference.path.clone())
        .collect();
    let ignored: HashSet<String> = repository.ignored(&candidates)?.into_iter().collect();
    findings.extend(
        paths
            .into_iter()
            .filter(|reference| !ignored.contains(&reference.path))
            .map(|reference| reference.finding),
    );
    findings.sort_by(|left, right| (&left.path, left.line).cmp(&(&right.path, right.line)));
    for finding in &findings {
        println!("{}:{} — {}", finding.path, finding.line, finding.problem);
    }
    println!("{} docs, {} findings", docs.len(), findings.len());
    if findings.is_empty() {
        Ok(())
    } else {
        Err(Failure::DocsCheckFailed)
    }
}

fn found(doc: &Doc, line: usize, problem: String) -> Finding {
    Finding {
        path: doc.path.clone(),
        line,
        problem,
    }
}

fn markers(doc: &Doc, parsed: &Parsed, findings: &mut Vec<Finding>) {
    for item in &parsed.prose {
        for word in item.text.split(|c: char| !c.is_ascii_alphanumeric()) {
            if MARKERS.contains(&word) {
                findings.push(found(
                    doc,
                    item.line,
                    format!("{word} marker left in the doc"),
                ));
            }
        }
    }
}

fn coverage(repository: &Repository, doc: &Doc, findings: &mut Vec<Finding>) {
    for cover in &doc.covers {
        if !repository
            .files
            .iter()
            .any(|file| glob::matches(&cover.pattern, file))
        {
            findings.push(found(
                doc,
                cover.line,
                format!("covers `{}`, which matches no file", cover.pattern),
            ));
        }
    }
    let is_index = doc.path.ends_with("/README.md");
    if doc.covers.is_empty() && doc.path.starts_with("docs/system/") && !is_index {
        findings.push(found(
            doc,
            1,
            "covers no code; list the paths it describes under `covers` in its front matter"
                .to_owned(),
        ));
    }
}
