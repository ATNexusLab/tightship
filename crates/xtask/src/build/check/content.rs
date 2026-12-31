//! Reads `plugin/content/`, the one authored copy of every piece, and checks its layout and front matter.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;
use std::str;

use serde::Deserialize;

use crate::build::check::options::{self, OptionsFile};
use crate::build::render::contract::{self, Contract};
use crate::diagnostics::{Diagnostic, with_path};
use crate::files;

/// The three kinds of piece a plugin ships.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Skill,
    Command,
    Agent,
}

impl Kind {
    /// The word the kind goes by in messages and tokens.
    pub fn noun(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Command => "command",
            Self::Agent => "agent",
        }
    }
}

/// The front matter a piece declares.
#[derive(Clone, Deserialize)]
pub struct FrontMatter {
    pub description: String,
    #[serde(rename = "argument-hint")]
    pub argument_hint: Option<String>,
    pub access: Option<String>,
    pub invocation: Option<String>,
}

/// A skill, command, or agent, with where its body starts in its file.
#[derive(Clone)]
pub struct Piece {
    pub kind: Kind,
    pub name: String,
    pub path: String,
    pub front_matter: Option<FrontMatter>,
    pub body: String,
    pub body_line: usize,
}

impl Piece {
    /// Whether only the adopter starts this command, by `invocation = "user"`.
    pub fn is_user_only(&self) -> bool {
        self.front_matter
            .as_ref()
            .and_then(|front_matter| front_matter.invocation.as_deref())
            == Some("user")
    }
}

/// A supporting file's body: Markdown that tokens fill, or bytes copied as they are.
#[derive(Clone)]
pub enum SupportingBody {
    Markdown(String),
    Copied(Vec<u8>),
}

/// A file a skill or a command carries for the agent to read on demand.
#[derive(Clone)]
pub struct SupportingFile {
    pub owner: Kind,
    pub owner_name: String,
    pub relative: String,
    pub path: String,
    pub body: SupportingBody,
}

/// A file of `plugin/content/` as read from disk.
#[derive(Clone)]
pub struct SourceFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Everything read from `plugin/content/`.
#[derive(Clone, Default)]
pub struct Content {
    pub files: Vec<SourceFile>,
    pub pieces: Vec<Piece>,
    pub supporting: Vec<SupportingFile>,
    pub options: Option<OptionsFile>,
    pub contract: Option<Contract>,
    pub vault_template: Option<String>,
}

/// Reads `plugin/content/`, reporting each problem as a diagnostic.
///
/// # Errors
///
/// When a file cannot be read, or one is a symbolic link.
pub fn read(root: &Path, diagnostics: &mut Vec<Diagnostic>) -> io::Result<Content> {
    let mut content = Content::default();
    let directory = root.join("plugin/content");
    if !directory.is_dir() {
        diagnostics.push(Diagnostic::general("plugin/content/ is missing".to_owned()));
        return Ok(content);
    }
    for file in files::files_under(&directory)? {
        let bytes = fs::read(&file).map_err(with_path(&file))?;
        let relative: Vec<String> = file
            .strip_prefix(root)
            .map_err(io::Error::other)?
            .components()
            .map(|component| component.as_os_str().to_string_lossy().into_owned())
            .collect();
        let path = relative.join("/");
        add_file(&mut content, &relative[2..], &path, &bytes, diagnostics);
        content.files.push(SourceFile { path, bytes });
    }
    let contract_file = content
        .files
        .iter()
        .find(|file| file.path == contract::PATH);
    if let Some(file) = contract_file
        && let Some(text) = utf8(&file.path, &file.bytes, diagnostics)
    {
        let contract = contract::read(&file.path, text, content.options.as_ref(), diagnostics);
        content.contract = Some(contract);
    }
    for supporting in &content.supporting {
        let has_owner = content
            .pieces
            .iter()
            .any(|piece| piece.kind == supporting.owner && piece.name == supporting.owner_name);
        if !has_owner {
            let name = &supporting.owner_name;
            let message = match supporting.owner {
                Kind::Command => format!("plugin/content/commands/{name}.md is missing"),
                Kind::Skill | Kind::Agent => {
                    format!("plugin/content/skills/{name}/ has no SKILL.md")
                }
            };
            diagnostics.push(Diagnostic::in_file(&supporting.path, message));
        }
    }
    check_names_are_unique(&content.pieces, diagnostics);
    Ok(content)
}

/// Whether a piece name is kebab case of at most 64 characters.
pub fn is_valid_name(text: &str) -> bool {
    text.len() <= 64
        && text.starts_with(|character: char| character.is_ascii_lowercase())
        && !text.ends_with('-')
        && !text.contains("--")
        && text.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

fn add_file(
    content: &mut Content,
    segments: &[String],
    path: &str,
    bytes: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
    let piece = match segments.as_slice() {
        ["options.toml"] => {
            if let Some(text) = utf8(path, bytes, diagnostics) {
                content.options = Some(options::read(path, text.to_owned(), diagnostics));
            }
            None
        }
        ["contract.md"] => None,
        ["vault-template", "AGENTS.md"] => {
            content.vault_template = utf8(path, bytes, diagnostics).map(str::to_owned);
            None
        }
        ["skills", skill, "SKILL.md"] => Some((Kind::Skill, (*skill).to_owned())),
        ["commands", file] if file.ends_with(".md") => {
            Some((Kind::Command, file.trim_end_matches(".md").to_owned()))
        }
        ["agents", file] if file.ends_with(".md") => {
            Some((Kind::Agent, file.trim_end_matches(".md").to_owned()))
        }
        ["skills", skill, rest @ ..] if !rest.is_empty() => {
            let relative = rest.join("/");
            let body = if relative.ends_with(".md") {
                match utf8(path, bytes, diagnostics) {
                    Some(text) => SupportingBody::Markdown(text.replace("\r\n", "\n")),
                    None => return,
                }
            } else {
                SupportingBody::Copied(bytes.to_vec())
            };
            content.supporting.push(SupportingFile {
                owner: Kind::Skill,
                owner_name: (*skill).to_owned(),
                relative,
                path: path.to_owned(),
                body,
            });
            None
        }
        ["commands", command, file] if file.ends_with(".md") => {
            if let Some(text) = utf8(path, bytes, diagnostics) {
                content.supporting.push(SupportingFile {
                    owner: Kind::Command,
                    owner_name: (*command).to_owned(),
                    relative: (*file).to_owned(),
                    path: path.to_owned(),
                    body: SupportingBody::Markdown(text.replace("\r\n", "\n")),
                });
            }
            None
        }
        _ => {
            diagnostics.push(Diagnostic::in_file(
                path,
                "not a piece; plugin/content/ holds skills/<name>/, commands/<name>.md, commands/<name>/<file>.md, agents/<name>.md, options.toml, contract.md and vault-template/AGENTS.md"
                    .to_owned(),
            ));
            None
        }
    };
    let Some((kind, name)) = piece else {
        return;
    };
    let Some(text) = utf8(path, bytes, diagnostics) else {
        return;
    };
    content
        .pieces
        .push(parse_piece(kind, name, path, text, diagnostics));
}

/// The bytes as text, reporting a file that is not UTF-8.
pub fn utf8<'bytes>(
    path: &str,
    bytes: &'bytes [u8],
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<&'bytes str> {
    match str::from_utf8(bytes) {
        Ok(text) => Some(text),
        Err(_) => {
            diagnostics.push(Diagnostic::in_file(path, "is not UTF-8".to_owned()));
            None
        }
    }
}

fn parse_piece(
    kind: Kind,
    name: String,
    path: &str,
    text: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Piece {
    let Some((front_matter, body, body_line)) = split_front_matter(text) else {
        diagnostics.push(Diagnostic::in_file(
            path,
            "front matter: no +++ block".to_owned(),
        ));
        return Piece {
            kind,
            name,
            path: path.to_owned(),
            front_matter: None,
            body: text.to_owned(),
            body_line: 1,
        };
    };
    Piece {
        kind,
        front_matter: validate(kind, &name, path, front_matter, diagnostics),
        name,
        path: path.to_owned(),
        body: body.replace("\r\n", "\n"),
        body_line,
    }
}

/// Splits a `+++` front matter from its body, with the line the body starts on.
pub fn split_front_matter(text: &str) -> Option<(&str, &str, usize)> {
    let after_opening = after_front_matter_opening(text)?;
    let mut offset = 0;
    for (index, line) in after_opening.split_inclusive('\n').enumerate() {
        if line.lines().next() == Some("+++") {
            let body = &after_opening[offset + line.len()..];
            return Some((&after_opening[..offset], body, index + 3));
        }
        offset += line.len();
    }
    None
}

/// Skips an opening `+++` line, including its line ending.
pub fn after_front_matter_opening(text: &str) -> Option<&str> {
    text.strip_prefix("+++\n")
        .or_else(|| text.strip_prefix("+++\r\n"))
}

fn validate(
    kind: Kind,
    file_name: &str,
    path: &str,
    front_matter: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<FrontMatter> {
    let table: toml::Table = match front_matter.parse() {
        Ok(table) => table,
        Err(error) => {
            diagnostics.push(Diagnostic::in_file(
                path,
                format!("front matter: {}", error.message()),
            ));
            return None;
        }
    };
    let (allowed, required): (&[&str], &[&str]) = match kind {
        Kind::Skill => (&["name", "description"], &["name", "description"]),
        Kind::Command => (
            &["name", "description", "argument-hint", "invocation"],
            &["name", "description"],
        ),
        Kind::Agent => (
            &["name", "description", "access"],
            &["name", "description", "access"],
        ),
    };
    let found_before = diagnostics.len();
    let mut reject = |reason: String| {
        diagnostics.push(Diagnostic::in_file(path, format!("front matter: {reason}")));
    };
    for (key, value) in &table {
        if !allowed.contains(&key.as_str()) {
            reject(format!("unknown key \"{key}\""));
        } else if !is_in_domain(key, value) {
            reject(format!("\"{key}\" is outside its domain"));
        }
    }
    for key in required {
        if !table.contains_key(*key) {
            reject(format!("missing key \"{key}\""));
        }
    }
    let declared_name = table.get("name").and_then(toml::Value::as_str);
    if let Some(declared_name) = declared_name
        && is_valid_name(declared_name)
        && declared_name != file_name
    {
        diagnostics.push(Diagnostic::in_file(
            path,
            format!("name \"{declared_name}\" differs from its file name \"{file_name}\""),
        ));
    }
    if diagnostics.len() > found_before {
        return None;
    }
    match table.try_into() {
        Ok(front_matter) => Some(front_matter),
        Err(error) => {
            diagnostics.push(Diagnostic::in_file(
                path,
                format!("front matter: {}", error.message()),
            ));
            None
        }
    }
}

/// Whether a text can be a piece's description: one line of at most 1024 characters.
pub fn is_description(text: &str) -> bool {
    fits_one_line(text, 1024)
}

fn fits_one_line(text: &str, maximum: usize) -> bool {
    !text.is_empty() && text.chars().count() <= maximum && !text.contains(['\n', '\r'])
}

fn is_in_domain(key: &str, value: &toml::Value) -> bool {
    let Some(text) = value.as_str() else {
        return false;
    };
    match key {
        "name" => is_valid_name(text),
        "description" => is_description(text),
        "argument-hint" => fits_one_line(text, 200),
        "access" => text == "read-only",
        "invocation" => text == "user",
        _ => false,
    }
}

fn check_names_are_unique(pieces: &[Piece], diagnostics: &mut Vec<Diagnostic>) {
    let mut owners = HashMap::new();
    for piece in pieces {
        if let Some(owner) = owners.get(piece.name.as_str()) {
            diagnostics.push(Diagnostic::in_file(
                &piece.path,
                format!("the name \"{}\" already belongs to {}", piece.name, owner),
            ));
        } else {
            owners.insert(piece.name.as_str(), piece.path.as_str());
        }
    }
}
