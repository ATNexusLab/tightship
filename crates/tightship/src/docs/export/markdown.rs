//! Parses the Markdown subset of presentation docs and inspects embedded image dimensions.

use std::fs;
use std::path::{Path, PathBuf};

use super::ExportError;

/// A parsed presentation document, split into top-level blocks.
#[derive(Debug, Default)]
pub(super) struct Document {
    pub blocks: Vec<Block>,
}

/// One top-level block of a presentation document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    BulletList(Vec<Vec<Inline>>),
    OrderedList(Vec<Vec<Inline>>),
    Table {
        headers: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    Image {
        alt: String,
        path: String,
    },
    Code(String),
    Rule,
}

/// One inline span inside a heading, paragraph, list item, or table cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
}

/// A loaded image ready to embed in PDF, Word, or slides.
pub(super) struct LoadedImage {
    pub bytes: Vec<u8>,
    pub kind: ImageKind,
    pub width_px: u32,
    pub height_px: u32,
}

/// Supported raster and vector image formats.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(super) enum ImageKind {
    Png,
    Jpeg,
    Svg,
}

impl ImageKind {
    /// File extension without a leading dot.
    pub(super) const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Svg => "svg",
        }
    }

    /// MIME content type for OOXML packages.
    pub(super) const fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Svg => "image/svg+xml",
        }
    }
}

/// Strips optional leading YAML front matter (`--- ... ---`) and parses Markdown blocks.
pub(super) fn parse(source: &str) -> Document {
    let text = source.trim_start_matches('\u{feff}');
    let lines: Vec<&str> = text.lines().collect();
    let mut index = skip_front_matter(&lines);
    let mut blocks = Vec::new();

    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            index += 1;
            continue;
        }
        if let Some(fence) = opening_fence(trimmed) {
            index += 1;
            let mut code = Vec::new();
            while index < lines.len() && !closing_fence(lines[index].trim(), fence) {
                code.push(lines[index]);
                index += 1;
            }
            if index < lines.len() {
                index += 1;
            }
            blocks.push(Block::Code(code.join("\n")));
            continue;
        }
        if is_rule(trimmed) {
            blocks.push(Block::Rule);
            index += 1;
            continue;
        }
        if let Some((level, content)) = parse_heading(trimmed) {
            blocks.push(Block::Heading {
                level,
                inlines: parse_inlines(content),
            });
            index += 1;
            continue;
        }
        if let Some((alt, path)) = parse_standalone_image(trimmed) {
            blocks.push(Block::Image { alt, path });
            index += 1;
            continue;
        }
        if index + 1 < lines.len() && is_table_separator(lines[index + 1].trim()) {
            let headers = split_table_row(trimmed)
                .into_iter()
                .map(|cell| parse_inlines(&cell))
                .collect();
            index += 2;
            let mut rows = Vec::new();
            while index < lines.len() {
                let row_line = lines[index].trim();
                if row_line.is_empty() || !row_line.contains('|') {
                    break;
                }
                rows.push(
                    split_table_row(row_line)
                        .into_iter()
                        .map(|cell| parse_inlines(&cell))
                        .collect(),
                );
                index += 1;
            }
            blocks.push(Block::Table { headers, rows });
            continue;
        }
        if bullet_item(trimmed).is_some() {
            let mut items = Vec::new();
            while index < lines.len() {
                let current = lines[index].trim();
                let Some(item) = bullet_item(current) else {
                    break;
                };
                items.push(parse_inlines(item));
                index += 1;
            }
            blocks.push(Block::BulletList(items));
            continue;
        }
        if ordered_item(trimmed).is_some() {
            let mut items = Vec::new();
            while index < lines.len() {
                let current = lines[index].trim();
                let Some(item) = ordered_item(current) else {
                    break;
                };
                items.push(parse_inlines(item));
                index += 1;
            }
            blocks.push(Block::OrderedList(items));
            continue;
        }

        let mut paragraph = Vec::new();
        while index < lines.len() {
            let current = lines[index].trim();
            if current.is_empty()
                || opening_fence(current).is_some()
                || is_rule(current)
                || parse_heading(current).is_some()
                || parse_standalone_image(current).is_some()
                || bullet_item(current).is_some()
                || ordered_item(current).is_some()
                || (index + 1 < lines.len() && is_table_separator(lines[index + 1].trim()))
            {
                break;
            }
            paragraph.push(current);
            index += 1;
        }
        blocks.push(Block::Paragraph(parse_inlines(&paragraph.join(" "))));
    }

    Document { blocks }
}

/// Flattens inline spans into plain text (for titles or alt fallbacks).
pub(super) fn plain_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for span in inlines {
        match span {
            Inline::Text(text) | Inline::Bold(text) | Inline::Italic(text) | Inline::Code(text) => {
                out.push_str(text);
            }
            Inline::Link { text, .. } => out.push_str(text),
        }
    }
    out
}

/// Resolves an image reference relative to `base_dir` and loads its bytes and dimensions.
///
/// # Errors
///
/// When the file cannot be read or its bytes are not a supported PNG, JPEG, or SVG image.
pub(super) fn load_image(base_dir: &Path, reference: &str) -> Result<LoadedImage, ExportError> {
    let resolved = resolve_path(base_dir, reference);
    let bytes =
        fs::read(&resolved).map_err(|error| ExportError::MissingImage(resolved.clone(), error))?;
    if let Some((width_px, height_px)) = png_dimensions(&bytes) {
        return Ok(LoadedImage {
            bytes,
            kind: ImageKind::Png,
            width_px,
            height_px,
        });
    }
    if let Some((width_px, height_px)) = jpeg_dimensions(&bytes) {
        return Ok(LoadedImage {
            bytes,
            kind: ImageKind::Jpeg,
            width_px,
            height_px,
        });
    }
    if is_svg(&bytes) {
        return Ok(LoadedImage {
            bytes,
            kind: ImageKind::Svg,
            width_px: 800,
            height_px: 450,
        });
    }
    Err(ExportError::UnsupportedImage(resolved))
}

fn resolve_path(base_dir: &Path, reference: &str) -> PathBuf {
    let candidate = Path::new(reference);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        base_dir.join(candidate)
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    (width > 0 && height > 0).then_some((width, height))
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut i = 2;
    while i + 3 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        if (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let len = usize::from(u16::from_be_bytes([bytes[i], bytes[i + 1]]));
        if len < 2 || i + len > bytes.len() {
            break;
        }
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) && len >= 7 {
            let height = u32::from(u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]));
            let width = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
            if width > 0 && height > 0 {
                return Some((width, height));
            }
        }
        i += len;
    }
    None
}

fn is_svg(bytes: &[u8]) -> bool {
    let Ok(prefix) = std::str::from_utf8(&bytes[..bytes.len().min(512)]) else {
        return false;
    };
    let trimmed = prefix.trim_start_matches('\u{feff}').trim_start();
    trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && trimmed.contains("<svg"))
}

fn skip_front_matter(lines: &[&str]) -> usize {
    if lines.first().map(|line| line.trim_end()) != Some("---") {
        return 0;
    }
    for (index, line) in lines.iter().enumerate().skip(1) {
        if line.trim_end() == "---" {
            return index + 1;
        }
    }
    0
}

fn opening_fence(trimmed: &str) -> Option<(char, usize)> {
    let mark = trimmed.chars().next()?;
    if mark != '`' && mark != '~' {
        return None;
    }
    let count = trimmed.chars().take_while(|c| *c == mark).count();
    (count >= 3).then_some((mark, count))
}

fn closing_fence(trimmed: &str, (mark, count): (char, usize)) -> bool {
    let run = trimmed.chars().take_while(|c| *c == mark).count();
    run >= count && trimmed[run * mark.len_utf8()..].trim().is_empty()
}

fn is_rule(trimmed: &str) -> bool {
    if trimmed.len() < 3 {
        return false;
    }
    let mut chars = trimmed.chars().filter(|c| !c.is_whitespace());
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && chars.clone().count() >= 2 && chars.all(|c| c == first)
}

fn parse_heading(trimmed: &str) -> Option<(u8, &str)> {
    let hashes = trimmed.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = trimmed[hashes..].strip_prefix(' ')?;
    let content = rest.trim().trim_end_matches('#').trim();
    Some((u8::try_from(hashes).unwrap_or(6), content))
}

fn parse_standalone_image(trimmed: &str) -> Option<(String, String)> {
    let rest = trimmed.strip_prefix("![")?;
    let (alt, after_alt) = rest.split_once("](")?;
    let target = after_alt.strip_suffix(')')?;
    let path = target
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(['<', '>']);
    (!path.is_empty()).then_some((alt.to_owned(), path.to_owned()))
}

fn is_table_separator(trimmed: &str) -> bool {
    if !trimmed.contains('|') && !trimmed.contains('-') {
        return false;
    }
    let cells = split_table_row(trimmed);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let clean = cell.trim().trim_matches(':');
            !clean.is_empty() && clean.chars().all(|c| c == '-')
        })
}

fn split_table_row(trimmed: &str) -> Vec<String> {
    let stripped = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or_else(|| trimmed.strip_prefix('|').unwrap_or(trimmed));
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut escaped = false;
    for ch in stripped.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '|' {
            cells.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_owned());
    cells
}

fn bullet_item(trimmed: &str) -> Option<&str> {
    trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .map(str::trim)
}

fn ordered_item(trimmed: &str) -> Option<&str> {
    let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    trimmed[digits..].strip_prefix(". ").map(str::trim)
}

/// Parses inline bold, italic, code spans, and Markdown links inside one block's text.
pub(super) fn parse_inlines(input: &str) -> Vec<Inline> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut rest = input;

    let flush = |plain: &mut String, spans: &mut Vec<Inline>| {
        if !plain.is_empty() {
            spans.push(Inline::Text(std::mem::take(plain)));
        }
    };

    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('`')
            && let Some((code, tail)) = after.split_once('`')
        {
            flush(&mut plain, &mut spans);
            spans.push(Inline::Code(code.to_owned()));
            rest = tail;
            continue;
        }
        if let Some(after) = rest.strip_prefix("**")
            && let Some((bold, tail)) = after.split_once("**")
            && !bold.is_empty()
        {
            flush(&mut plain, &mut spans);
            spans.push(Inline::Bold(bold.to_owned()));
            rest = tail;
            continue;
        }
        if let Some(after) = rest.strip_prefix('*')
            && !after.starts_with('*')
            && let Some((italic, tail)) = after.split_once('*')
            && !italic.is_empty()
        {
            flush(&mut plain, &mut spans);
            spans.push(Inline::Italic(italic.to_owned()));
            rest = tail;
            continue;
        }
        if let Some(after) = rest.strip_prefix('[')
            && let Some((label, tail)) = after.split_once("](")
            && let Some((url, after_link)) = tail.split_once(')')
            && !label.is_empty()
        {
            flush(&mut plain, &mut spans);
            spans.push(Inline::Link {
                text: label.to_owned(),
                url: url.trim().to_owned(),
            });
            rest = after_link;
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        plain.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    flush(&mut plain, &mut spans);
    spans
}
