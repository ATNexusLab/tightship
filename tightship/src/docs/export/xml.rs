//! XML escaping and OOXML ZIP archive helpers shared by Word and slides export.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::ExportError;

/// Maximum uncompressed size read from a single template entry (64 MiB).
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

/// Escapes text for safe placement in XML elements and attribute values.
pub(super) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Reads every entry of a ZIP package into memory without extracting paths to disk.
///
/// # Errors
///
/// When the archive cannot be opened, contains invalid ZIP data, or has an oversized entry.
pub(super) fn read_package(path: &Path) -> Result<BTreeMap<String, Vec<u8>>, ExportError> {
    let file =
        File::open(path).map_err(|error| ExportError::TemplateIo(path.to_path_buf(), error))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|error| ExportError::InvalidTemplate(path.to_path_buf(), error.to_string()))?;
    let mut entries = BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| ExportError::InvalidTemplate(path.to_path_buf(), error.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|error| ExportError::InvalidTemplate(path.to_path_buf(), error.to_string()))?
            .into_owned();
        if entry.size() > MAX_ENTRY_BYTES {
            return Err(ExportError::InvalidTemplate(
                path.to_path_buf(),
                format!("entry {name} exceeds size limit"),
            ));
        }
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(MAX_ENTRY_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| ExportError::InvalidTemplate(path.to_path_buf(), error.to_string()))?;
        if bytes.len() as u64 > MAX_ENTRY_BYTES {
            return Err(ExportError::InvalidTemplate(
                path.to_path_buf(),
                format!("entry {name} exceeds size limit"),
            ));
        }
        entries.insert(name, bytes);
    }
    Ok(entries)
}

/// Writes an in-memory map of OOXML entries into a compressed ZIP archive at `path`.
///
/// # Errors
///
/// When parent directories or the output file cannot be created or written.
pub(super) fn write_package(
    path: &Path,
    entries: &BTreeMap<String, Vec<u8>>,
) -> Result<(), ExportError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| ExportError::OutputIo(path.to_path_buf(), error))?;
    }
    let file =
        File::create(path).map_err(|error| ExportError::OutputIo(path.to_path_buf(), error))?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, data) in entries {
        writer
            .start_file(name, options)
            .map_err(|error| ExportError::OutputZip(path.to_path_buf(), error.to_string()))?;
        writer
            .write_all(data)
            .map_err(|error| ExportError::OutputIo(path.to_path_buf(), error))?;
    }
    writer
        .finish()
        .map_err(|error| ExportError::OutputZip(path.to_path_buf(), error.to_string()))?;
    Ok(())
}

/// Ensures `[Content_Types].xml` declares a `<Default>` entry for `extension` and `content_type`.
pub(super) fn ensure_default_content_type(
    xml: &str,
    extension: &str,
    content_type: &str,
) -> String {
    let marker = format!("Extension=\"{extension}\"");
    if xml.contains(&marker) {
        return xml.to_owned();
    }
    let tag = format!(
        "  <Default Extension=\"{}\" ContentType=\"{}\"/>\n",
        escape(extension),
        escape(content_type)
    );
    insert_before_closing_tag(xml, "</Types>", &tag)
}

/// Ensures `[Content_Types].xml` declares an `<Override>` for `part_name` and `content_type`.
pub(super) fn ensure_override_content_type(
    xml: &str,
    part_name: &str,
    content_type: &str,
) -> String {
    let marker = format!("PartName=\"{part_name}\"");
    if xml.contains(&marker) {
        return xml.to_owned();
    }
    let tag = format!(
        "  <Override PartName=\"{}\" ContentType=\"{}\"/>\n",
        escape(part_name),
        escape(content_type)
    );
    insert_before_closing_tag(xml, "</Types>", &tag)
}

/// Returns the next unused `rId<N>` numeric suffix across a `.rels` XML string.
pub(super) fn next_rel_id(rels_xml: &str) -> u32 {
    let mut max_id = 0u32;
    let mut rest = rels_xml;
    while let Some(pos) = rest.find("Id=\"rId") {
        let after = &rest[pos + 7..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(value) = digits.parse::<u32>() {
            max_id = max_id.max(value);
        }
        rest = after;
    }
    max_id + 1
}

/// Appends one `<Relationship>` element before `</Relationships>`.
pub(super) fn append_relationship(
    rels_xml: &str,
    id: &str,
    rel_type: &str,
    target: &str,
) -> String {
    let tag = format!(
        "  <Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"/>\n",
        escape(id),
        escape(rel_type),
        escape(target)
    );
    insert_before_closing_tag(rels_xml, "</Relationships>", &tag)
}

/// Inserts `snippet` right before the last occurrence of `closing_tag`.
pub(super) fn insert_before_closing_tag(xml: &str, closing_tag: &str, snippet: &str) -> String {
    match xml.rfind(closing_tag) {
        Some(pos) => format!("{}{snippet}{}", &xml[..pos], &xml[pos..]),
        None => format!("{xml}{snippet}"),
    }
}

/// Extracts the value of an XML attribute `name="..."` inside a tag slice.
pub(super) fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let (_, after) = tag.split_once(&needle)?;
    let (value, _) = after.split_once('"')?;
    Some(value)
}

/// Scales pixel dimensions to fit inside `max_w_emu` x `max_h_emu`, preserving aspect ratio.
pub(super) fn fit_emu(width_px: u32, height_px: u32, max_w_emu: u64, max_h_emu: u64) -> (u64, u64) {
    // 1 pixel at 96 DPI = 9,525 EMU.
    let raw_w = u64::from(width_px.max(1)) * 9_525;
    let raw_h = u64::from(height_px.max(1)) * 9_525;
    let scale_w = (max_w_emu as f64) / (raw_w as f64);
    let scale_h = (max_h_emu as f64) / (raw_h as f64);
    let scale = scale_w.min(scale_h).min(1.0);
    let w = ((raw_w as f64) * scale).round().max(9_525.0) as u64;
    let h = ((raw_h as f64) * scale).round().max(9_525.0) as u64;
    (w, h)
}
