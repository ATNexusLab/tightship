//! Applies a harness's own `content/` over the canonical pieces, section by section or as a whole.

use std::cmp::Reverse;
use std::fs;
use std::io;
use std::ops::Range;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::build::check::content::{
    self, Content, Piece, SupportingBody, SupportingFile, is_description, split_front_matter,
};
use crate::build::check::headings::{self, Section};
use crate::build::harness::Harness;
use crate::build::render::contract;
use crate::diagnostics::{Diagnostic, with_path};
use crate::files::{self, slash_path};

/// An override file as read, for the checks its text goes through.
pub struct Override {
    pub path: String,
    pub text: String,
    pub body: String,
    pub body_line: usize,
    pub in_piece: bool,
}

/// The content one harness ships, the overrides behind it, and a line for each change they made.
pub struct Overridden {
    pub content: Content,
    pub overrides: Vec<Override>,
    pub applied: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    whole: Option<Whole>,
    description: Option<Description>,
    #[serde(default)]
    replace: Vec<Change>,
    #[serde(default)]
    remove: Vec<Change>,
    #[serde(default)]
    add: Vec<Addition>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Whole {
    reason: Option<String>,
    reviewed: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Description {
    text: String,
    reason: Option<String>,
    reviewed: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    section: Vec<String>,
    reason: Option<String>,
    reviewed: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Addition {
    section: Vec<String>,
    after: Vec<String>,
    reason: Option<String>,
}

/// Reads `plugin/harnesses/<harness>/content/` and applies each file to the canonical text at the same path.
///
/// # Errors
///
/// When a file cannot be read, or one is a symbolic link.
pub fn apply(
    root: &Path,
    harness: &Harness,
    canonical: &Content,
    diagnostics: &mut Vec<Diagnostic>,
) -> io::Result<Overridden> {
    let mut overridden = Overridden {
        content: canonical.clone(),
        overrides: Vec::new(),
        applied: Vec::new(),
    };
    let folder = root
        .join("plugin/harnesses")
        .join(&harness.name)
        .join("content");
    if !folder.is_dir() {
        return Ok(overridden);
    }
    for file in files::files_under(&folder)? {
        let bytes = fs::read(&file).map_err(with_path(&file))?;
        let relative = slash_path(file.strip_prefix(&folder).map_err(io::Error::other)?);
        let mut merge = Merge {
            path: format!("plugin/harnesses/{}/content/{relative}", harness.name),
            canonical_path: format!("plugin/content/{relative}"),
            relative,
            applied: &mut overridden.applied,
            diagnostics,
        };
        let applied = merge.apply_file(&bytes, &mut overridden.content);
        overridden.overrides.extend(applied);
    }
    Ok(overridden)
}

struct Merge<'build> {
    path: String,
    canonical_path: String,
    relative: String,
    applied: &'build mut Vec<String>,
    diagnostics: &'build mut Vec<Diagnostic>,
}

enum Target<'content> {
    Piece(&'content mut Piece),
    Supporting(&'content mut String),
    Contract,
}

impl Merge<'_> {
    fn reject(&mut self, message: String) {
        self.diagnostics
            .push(Diagnostic::in_file(&self.path, message));
    }

    fn report(&mut self, change: String, reason: Option<&str>) {
        let reason = reason.unwrap_or_default();
        self.applied
            .push(format!("{}: {change} ({reason})", self.relative));
    }

    fn apply_file(&mut self, bytes: &[u8], content: &mut Content) -> Option<Override> {
        if !content
            .files
            .iter()
            .any(|file| file.path == self.canonical_path)
        {
            self.reject(format!(
                "overrides {}, which does not exist",
                self.canonical_path
            ));
            return None;
        }
        let Some(target) = self.target(content) else {
            self.reject("an override reaches only the Markdown of a skill, a command, an agent, or the contract".to_owned());
            return None;
        };
        let text = content::utf8(&self.path, bytes, self.diagnostics)?.replace("\r\n", "\n");
        let Some((front_matter, body, body_line)) = split_front_matter(&text) else {
            self.reject("front matter: no +++ block".to_owned());
            return None;
        };
        let declaration: Declaration = match toml::from_str(front_matter) {
            Ok(declaration) => declaration,
            Err(error) => {
                self.reject(format!("front matter: {}", error.message()));
                return None;
            }
        };
        let in_piece = matches!(target, Target::Piece(_));
        match target {
            Target::Piece(piece) => {
                self.describe(&declaration, piece);
                piece.body = self.merge(&declaration, &piece.body, body, body_line);
            }
            Target::Supporting(supporting) => {
                self.refuse_description(&declaration);
                let merged = self.merge(&declaration, supporting, body, body_line);
                *supporting = merged.trim_start_matches('\n').to_owned();
            }
            Target::Contract => {
                self.refuse_description(&declaration);
                self.merge_contract(&declaration, content, body, body_line);
            }
        }
        Some(Override {
            path: self.path.clone(),
            body: body.to_owned(),
            body_line,
            in_piece,
            text,
        })
    }

    fn target<'content>(&self, content: &'content mut Content) -> Option<Target<'content>> {
        let path = &self.canonical_path;
        if path == contract::PATH {
            return Some(Target::Contract);
        }
        let piece = content.pieces.iter_mut().find(|piece| piece.path == *path);
        if let Some(piece) = piece {
            return Some(Target::Piece(piece));
        }
        content
            .supporting
            .iter_mut()
            .filter(|supporting| supporting.path == *path)
            .find_map(
                |supporting: &mut SupportingFile| match &mut supporting.body {
                    SupportingBody::Markdown(text) => Some(Target::Supporting(text)),
                    SupportingBody::Copied(_) => None,
                },
            )
    }

    fn refuse_description(&mut self, declaration: &Declaration) {
        if declaration.description.is_some() {
            self.reject("[description] works only in a skill, a command, or an agent".to_owned());
        }
    }

    fn describe(&mut self, declaration: &Declaration, piece: &mut Piece) {
        let (Some(description), Some(front_matter)) =
            (&declaration.description, &mut piece.front_matter)
        else {
            return;
        };
        let subject = "the description";
        self.check_reason(subject, description.reason.as_deref());
        self.check_review(
            subject,
            &front_matter.description,
            description.reviewed.as_deref(),
        );
        if !is_description(&description.text) {
            self.reject("[description] text must be 1 to 1024 characters in one line".to_owned());
        }
        front_matter.description.clone_from(&description.text);
        self.report(
            "changed the description".to_owned(),
            description.reason.as_deref(),
        );
    }

    fn merge_contract(
        &mut self,
        declaration: &Declaration,
        content: &mut Content,
        body: &str,
        body_line: usize,
    ) {
        // A contract that did not parse is already reported, once, against the canonical file.
        let Some(canonical) = content.contract.as_ref().filter(|file| file.is_valid()) else {
            return;
        };
        let canonical_body = split_front_matter(&canonical.text)
            .map_or(canonical.text.as_str(), |(_, body, _)| body);
        let front_matter = &canonical.text[..canonical.text.len() - canonical_body.len()];
        let merged = self.merge(declaration, canonical_body, body, body_line);
        let kept = headings::sections(&merged);
        let mut lost = false;
        for (heading, option) in canonical.gated() {
            if !kept
                .iter()
                .any(|section| section.path == [heading.as_str()])
            {
                lost = true;
                self.reject(format!(
                    "the section \"{heading}\" is gated by \"{option}\", so an override may replace it and not remove it"
                ));
            }
        }
        if !lost {
            let text = format!("{front_matter}{merged}");
            content.contract = Some(contract::read_overridden(
                &self.path,
                &text,
                content.options.as_ref(),
                self.diagnostics,
            ));
        }
    }

    fn merge(
        &mut self,
        declaration: &Declaration,
        canonical: &str,
        body: &str,
        body_line: usize,
    ) -> String {
        let changes_sections = !declaration.replace.is_empty()
            || !declaration.remove.is_empty()
            || !declaration.add.is_empty();
        let Some(whole) = &declaration.whole else {
            if !changes_sections && declaration.description.is_none() {
                self.reject("front matter: declares no change".to_owned());
            }
            return self.merge_sections(declaration, canonical, body, body_line);
        };
        if changes_sections {
            self.reject(
                "[whole] replaces the entire text, so no section change goes with it".to_owned(),
            );
        }
        if body.trim().is_empty() {
            self.reject("[whole] needs the new text in the body".to_owned());
        }
        self.check_reason("[whole]", whole.reason.as_deref());
        self.check_review("the text", canonical, whole.reviewed.as_deref());
        self.report(
            "replaced the whole text".to_owned(),
            whole.reason.as_deref(),
        );
        body.to_owned()
    }

    fn merge_sections(
        &mut self,
        declaration: &Declaration,
        canonical: &str,
        body: &str,
        body_line: usize,
    ) -> String {
        self.check_overlaps(declaration);
        let sections = headings::sections(canonical);
        let declared: Vec<&[String]> = declaration
            .replace
            .iter()
            .map(|change| change.section.as_slice())
            .chain(declaration.add.iter().map(|added| added.section.as_slice()))
            .collect();
        let mut blocks = self.blocks(&declared, body, body_line).into_iter();
        let mut edits: Vec<Edit> = Vec::new();
        for change in &declaration.replace {
            let block = blocks.next().flatten();
            if let Some(section) = self.changed_section(change, &sections, canonical) {
                self.check_level(&change.section, section.level, block.as_ref());
                edits.push(Edit::new(section.range.clone(), section.level, block));
            }
            let name = quoted(&change.section);
            self.report(format!("replaced {name}"), change.reason.as_deref());
        }
        for change in &declaration.remove {
            if let Some(section) = self.changed_section(change, &sections, canonical) {
                edits.push(Edit::new(section.range.clone(), section.level, None));
            }
            let name = quoted(&change.section);
            self.report(format!("removed {name}"), change.reason.as_deref());
        }
        for added in &declaration.add {
            let block = blocks.next().flatten();
            if let Some(anchor) = self.anchor(added, &sections) {
                self.check_level(&added.section, anchor.level, block.as_ref());
                let end = anchor.range.end;
                edits.push(Edit::new(end..end, anchor.level, block));
            }
            let name = quoted(&added.section);
            self.report(format!("added {name}"), added.reason.as_deref());
        }
        edited(canonical, edits)
    }

    fn changed_section<'sections, 'text>(
        &mut self,
        change: &Change,
        sections: &'sections [Section<'text>],
        canonical: &str,
    ) -> Option<&'sections Section<'text>> {
        let subject = format!("the section {}", quoted(&change.section));
        self.check_reason(&subject, change.reason.as_deref());
        let section = self.find(sections, &change.section)?;
        self.check_review(
            &subject,
            &canonical[section.range.clone()],
            change.reviewed.as_deref(),
        );
        Some(section)
    }

    fn anchor<'sections, 'text>(
        &mut self,
        added: &Addition,
        sections: &'sections [Section<'text>],
    ) -> Option<&'sections Section<'text>> {
        let name = quoted(&added.section);
        self.check_reason(&format!("the section {name}"), added.reason.as_deref());
        if sections.iter().any(|section| section.path == added.section) {
            self.reject(format!(
                "the section {name} already exists in {}; use [[replace]]",
                self.canonical_path
            ));
        }
        let parent = |path: &[String]| path.split_last().map(|(_, parent)| parent.to_vec());
        if parent(&added.section) != parent(&added.after) {
            self.reject(format!(
                "the section {name} and the one it goes after, {}, must be in the same section",
                quoted(&added.after)
            ));
        }
        self.find(sections, &added.after)
    }

    fn find<'sections, 'text>(
        &mut self,
        sections: &'sections [Section<'text>],
        path: &[String],
    ) -> Option<&'sections Section<'text>> {
        let mut matching = sections.iter().filter(|section| section.path == path);
        let found = matching.next();
        let problem = match (found, matching.next()) {
            (None, _) => "does not exist",
            (Some(_), Some(_)) => "appears more than once",
            (Some(_), None) => return found,
        };
        self.reject(format!(
            "the section {} {problem} in {}",
            quoted(path),
            self.canonical_path
        ));
        None
    }

    fn check_overlaps(&mut self, declaration: &Declaration) {
        let changed: Vec<&[String]> = declaration
            .replace
            .iter()
            .chain(&declaration.remove)
            .map(|change| change.section.as_slice())
            .collect();
        let added: Vec<&[String]> = declaration
            .add
            .iter()
            .map(|added| added.section.as_slice())
            .collect();
        let mut overlaps = Vec::new();
        for (index, one) in changed.iter().enumerate() {
            for other in &changed[index + 1..] {
                if one.starts_with(other) || other.starts_with(one) {
                    overlaps.push((*one, *other));
                }
            }
            for other in &added {
                if other.len() > one.len() && other.starts_with(one) {
                    overlaps.push((*one, *other));
                }
            }
        }
        for (index, one) in added.iter().enumerate() {
            for other in added[index + 1..].iter().filter(|other| *other == one) {
                overlaps.push((*one, *other));
            }
        }
        for (one, other) in overlaps {
            self.reject(format!(
                "{} and {} change the same text",
                quoted(one),
                quoted(other)
            ));
        }
    }

    /// The body's text of each declared section, in the order declared; a missing one is reported.
    fn blocks(
        &mut self,
        declared: &[&[String]],
        body: &str,
        body_line: usize,
    ) -> Vec<Option<Block>> {
        let titles: Vec<&str> = declared
            .iter()
            .map(|path| path.last().map_or("", String::as_str))
            .collect();
        let headings = headings::headings(body);
        let opening = headings.first().map_or(body.len(), |first| first.start);
        if !body[..opening].trim().is_empty() {
            self.reject("the body holds text before the first declared section".to_owned());
        }
        let mut starts: Vec<&headings::Heading> = Vec::new();
        for heading in &headings {
            if titles.contains(&heading.text) {
                starts.push(heading);
            } else if starts
                .last()
                .is_none_or(|start| heading.level <= start.level)
            {
                let line = body_line + body[..heading.start].matches('\n').count();
                self.diagnostics.push(Diagnostic::at_line(
                    &self.path,
                    line,
                    format!(
                        "the heading \"{}\" is under no [[replace]] or [[add]]",
                        heading.text
                    ),
                ));
            }
        }
        let mut blocks = Vec::new();
        for (index, title) in titles.iter().enumerate() {
            let found: Vec<usize> = (0..starts.len())
                .filter(|start| starts[*start].text == *title)
                .collect();
            let is_repeated = titles[..index].contains(title);
            blocks.push(match found.as_slice() {
                [start] if !is_repeated => {
                    let end = starts.get(start + 1).map_or(body.len(), |next| next.start);
                    Some(Block {
                        level: starts[*start].level,
                        text: body[starts[*start].start..end].trim_end().to_owned(),
                    })
                }
                [] => {
                    self.reject(format!("the body has no heading \"{title}\""));
                    None
                }
                _ if is_repeated => None,
                _ => {
                    self.reject(format!(
                        "the heading \"{title}\" appears more than once in the body; replace the sections that hold it"
                    ));
                    None
                }
            });
        }
        blocks
    }

    fn check_level(&mut self, path: &[String], level: usize, block: Option<&Block>) {
        if block.is_some_and(|block| block.level != level) {
            self.reject(format!(
                "the heading of {} must open with {}",
                quoted(path),
                "#".repeat(level)
            ));
        }
    }

    fn check_reason(&mut self, subject: &str, reason: Option<&str>) {
        let is_one_line =
            |reason: &str| !reason.trim().is_empty() && !reason.contains(['\n', '\r']);
        if !reason.is_some_and(is_one_line) {
            self.reject(format!("{subject} needs a reason, in one line"));
        }
    }

    fn check_review(&mut self, subject: &str, canonical: &str, reviewed: Option<&str>) {
        let current = fingerprint(canonical);
        if reviewed != Some(current.as_str()) {
            self.reject(format!(
                "{subject} of {} is not the one this override was reviewed against; read it, adjust the override, and set reviewed = \"{current}\"",
                self.canonical_path
            ));
        }
    }
}

struct Block {
    level: usize,
    text: String,
}

struct Edit {
    range: Range<usize>,
    level: usize,
    text: Option<String>,
}

impl Edit {
    fn new(range: Range<usize>, level: usize, block: Option<Block>) -> Self {
        Self {
            range,
            level,
            text: block.map(|block| block.text),
        }
    }
}

/// The canonical text with each edit in place, one blank line around what an edit wrote.
fn edited(canonical: &str, mut edits: Vec<Edit>) -> String {
    if edits.is_empty() {
        return canonical.to_owned();
    }
    // Where two sections are added at the same point, the deeper one closes its parent first.
    edits.sort_by_key(|edit| (edit.range.start, edit.range.end, Reverse(edit.level)));
    let mut merged = String::with_capacity(canonical.len());
    let mut copied_up_to = 0;
    for edit in edits {
        merged.push_str(
            canonical
                .get(copied_up_to..edit.range.start)
                .unwrap_or_default(),
        );
        copied_up_to = copied_up_to.max(edit.range.end);
        if let Some(text) = edit.text {
            if !merged.trim().is_empty() {
                merged.truncate(merged.trim_end().len());
                merged.push_str("\n\n");
            }
            merged.push_str(&text);
            merged.push_str("\n\n");
        }
    }
    merged.push_str(&canonical[copied_up_to..]);
    merged.truncate(merged.trim_end().len());
    merged.push('\n');
    merged
}

/// The first 8 hexadecimal digits of the SHA-256 of a text, without the blank space around it.
fn fingerprint(text: &str) -> String {
    Sha256::digest(text.trim().as_bytes())
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn quoted(path: &[String]) -> String {
    format!("\"{}\"", path.join(" > "))
}
