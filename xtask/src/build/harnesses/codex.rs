//! What the Codex plugin adds to the shared layout: native skills and local installation metadata.

use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::build::check::content::{Content, Kind, Piece};
use crate::build::harness::Harness;
use crate::build::render;
use crate::build::render::binary::Binary;
use crate::build::render::contract::Part;

/// Renders a Codex plugin into staging and returns its path and file count.
///
/// # Errors
///
/// When a piece cannot be rendered or a file cannot be written.
pub fn render(
    root: &Path,
    harness: &Harness,
    content: &Content,
    parts: &[Part],
    binaries: &[Binary],
) -> io::Result<(PathBuf, usize)> {
    let plugin = &harness.plugin;
    let manifest = render::pretty_json(&json!({
        "name": plugin.name,
        "version": crate::workspace::version(root)?,
        "description": plugin.description,
        "author": { "name": plugin.author },
        "repository": plugin.repository,
        "license": plugin.license,
        "skills": "./skills/",
    }))?;
    let installation = render::pretty_json(&json!({
        "command": harness.install.command,
        "home_environment": "CODEX_HOME",
        "manifest": harness.dist.manifest,
        "marketplace_file": ".agents/plugins/marketplace.json",
        "marketplace": {
            "name": plugin.name,
            "plugins": [{
                "name": plugin.name,
                "source": { "source": "local", "path": "" },
            }],
        },
        "hooks_file": "hooks.json",
        "session_start": {
            "hooks": [{ "type": "command", "command": "" }],
        },
    }))?;
    let layout = render::Layout {
        manifest,
        commands_as_files: false,
        document,
        extra: vec![("local-install.json".to_owned(), installation)],
    };
    render::assemble(root, harness, content, parts, binaries, layout)
}

fn document(piece: &Piece, harness: &Harness) -> io::Result<String> {
    let mut document = render::document(piece, harness, &[])?;
    if piece.kind != Kind::Agent && piece.body.contains("`tightship ") {
        document.push_str(
            "\nWhen running a `tightship` command from these instructions, use the absolute path to \
             `../../bin/tightship` on macOS or Linux, or `../../bin/tightship.cmd` on Windows, \
             relative to this skill file. Quote the launcher path and keep the command's working directory.\n",
        );
    }
    Ok(document)
}
