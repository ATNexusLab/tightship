//! Generates OOXML Word (`.docx`) documents from presentation Markdown, with optional templates.

use std::collections::BTreeMap;
use std::path::Path;

use super::markdown::{Block, Document, ImageKind, Inline, LoadedImage};
use super::xml;
use super::{ExportError, Metadata};

const IMAGE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

/// Maximum inline image width (6.2 inches) and height (7.5 inches) in EMU.
const MAX_IMG_W_EMU: u64 = 5_669_280;
const MAX_IMG_H_EMU: u64 = 6_858_000;

/// Heading style IDs resolved from a template's `word/styles.xml`, falling back to Word defaults.
struct HeadingStyles {
    h1: String,
    h2: String,
    h3: String,
    h4: String,
}

impl Default for HeadingStyles {
    fn default() -> Self {
        Self {
            h1: "Heading1".to_owned(),
            h2: "Heading2".to_owned(),
            h3: "Heading3".to_owned(),
            h4: "Heading4".to_owned(),
        }
    }
}

/// Exports `document` to a `.docx` file at `output`, preserving `template`'s styles and headers.
///
/// # Errors
///
/// When an embedded image is not PNG/JPEG, or reading the template / writing the package fails.
pub(super) fn export(
    document: &Document,
    images: &[LoadedImage],
    metadata: &Metadata<'_>,
    template: Option<&Path>,
    output: &Path,
) -> Result<(), ExportError> {
    for image in images {
        if image.kind == ImageKind::Svg {
            return Err(ExportError::RasterImageRequired("docx"));
        }
    }

    let mut entries = match template {
        Some(path) => xml::read_package(path)?,
        None => default_scaffold(),
    };

    let styles_xml = entries
        .get("word/styles.xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .unwrap_or("");
    let heading_styles = resolve_heading_styles(styles_xml);

    let existing_doc = entries
        .get("word/document.xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .unwrap_or("");
    let sect_pr = extract_sect_pr(existing_doc).unwrap_or_else(default_sect_pr);

    let mut rels_xml = entries
        .get("word/_rels/document.xml.rels")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(str::to_owned)
        .unwrap_or_else(default_doc_rels);

    let mut content_types = entries
        .get("[Content_Types].xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(str::to_owned)
        .unwrap_or_else(default_content_types);

    let first_rid = xml::next_rel_id(&rels_xml);
    let mut image_rids = Vec::with_capacity(images.len());
    for (rid_num, (index, image)) in (first_rid..).zip(images.iter().enumerate()) {
        let ext = image.kind.extension();
        let media_name = format!("tightship-img-{index}.{ext}");
        let rid = format!("rId{rid_num}");
        entries.insert(format!("word/media/{media_name}"), image.bytes.clone());
        rels_xml = xml::append_relationship(
            &rels_xml,
            &rid,
            IMAGE_REL_TYPE,
            &format!("media/{media_name}"),
        );
        content_types =
            xml::ensure_default_content_type(&content_types, ext, image.kind.content_type());
        image_rids.push(rid);
    }

    let body = render_body(
        document,
        images,
        &image_rids,
        metadata,
        &heading_styles,
        &sect_pr,
    );
    let doc_xml = wrap_document(&body);

    entries.insert("word/document.xml".to_owned(), doc_xml.into_bytes());
    entries.insert(
        "word/_rels/document.xml.rels".to_owned(),
        rels_xml.into_bytes(),
    );
    entries.insert("[Content_Types].xml".to_owned(), content_types.into_bytes());

    xml::write_package(output, &entries)
}

fn resolve_heading_styles(styles_xml: &str) -> HeadingStyles {
    let mut styles = HeadingStyles::default();
    let mut rest = styles_xml;
    while let Some(start) = rest.find("<w:style ") {
        let after = &rest[start..];
        let Some(end) = after.find("</w:style>") else {
            break;
        };
        let block = &after[..end];
        if let Some(open_end) = block.find('>') {
            let open_tag = &block[..open_end];
            if let Some(style_id) = xml::attr(open_tag, "w:styleId")
                && let Some(name_start) = block.find("<w:name ")
                && let Some(name_end) = block[name_start..].find('>')
                && let Some(name) = xml::attr(&block[name_start..name_start + name_end], "w:val")
            {
                match name.to_ascii_lowercase().as_str() {
                    "heading 1" => styles.h1 = style_id.to_owned(),
                    "heading 2" => styles.h2 = style_id.to_owned(),
                    "heading 3" => styles.h3 = style_id.to_owned(),
                    "heading 4" => styles.h4 = style_id.to_owned(),
                    _ => {}
                }
            }
        }
        rest = &after[end + 10..];
    }
    styles
}

fn extract_sect_pr(doc_xml: &str) -> Option<String> {
    let start = doc_xml.rfind("<w:sectPr")?;
    let end_rel = doc_xml[start..].find("</w:sectPr>")?;
    Some(doc_xml[start..start + end_rel + "</w:sectPr>".len()].to_owned())
}

fn default_sect_pr() -> String {
    r#"<w:sectPr>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="708" w:footer="708" w:gutter="0"/>
    </w:sectPr>"#
        .to_owned()
}

fn wrap_document(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
  <w:body>
{body}
  </w:body>
</w:document>"#
    )
}

fn render_body(
    document: &Document,
    images: &[LoadedImage],
    image_rids: &[String],
    metadata: &Metadata<'_>,
    styles: &HeadingStyles,
    sect_pr: &str,
) -> String {
    let mut out = String::new();
    if let Some(title) = metadata.title
        && !matches!(
            document.blocks.first(),
            Some(Block::Heading { level: 1, .. })
        )
    {
        out.push_str(&heading_xml(&styles.h1, &[Inline::Text(title.to_owned())]));
    }
    if let Some(date) = metadata.date {
        out.push_str(&format!(
            "    <w:p><w:r><w:rPr><w:color w:val=\"6B7280\"/><w:sz w:val=\"18\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>\n",
            xml::escape(date)
        ));
    }

    let mut image_index = 0usize;
    let mut doc_pr_id = 1u32;
    for block in &document.blocks {
        match block {
            Block::Heading { level, inlines } => {
                let style = match level {
                    1 => &styles.h1,
                    2 => &styles.h2,
                    3 => &styles.h3,
                    _ => &styles.h4,
                };
                out.push_str(&heading_xml(style, inlines));
            }
            Block::Paragraph(inlines) => {
                out.push_str(&format!("    <w:p>{}</w:p>\n", runs_xml(inlines)));
            }
            Block::BulletList(items) => {
                for item in items {
                    out.push_str(&format!(
                        "    <w:p><w:pPr><w:ind w:left=\"360\" w:hanging=\"180\"/></w:pPr><w:r><w:t xml:space=\"preserve\">• </w:t></w:r>{}</w:p>\n",
                        runs_xml(item)
                    ));
                }
            }
            Block::OrderedList(items) => {
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&format!(
                        "    <w:p><w:pPr><w:ind w:left=\"360\" w:hanging=\"220\"/></w:pPr><w:r><w:t xml:space=\"preserve\">{}. </w:t></w:r>{}</w:p>\n",
                        i + 1,
                        runs_xml(item)
                    ));
                }
            }
            Block::Table { headers, rows } => {
                out.push_str(&table_xml(headers, rows));
            }
            Block::Image { alt, .. } => {
                if let (Some(loaded), Some(rid)) =
                    (images.get(image_index), image_rids.get(image_index))
                {
                    let (cx, cy) = xml::fit_emu(
                        loaded.width_px,
                        loaded.height_px,
                        MAX_IMG_W_EMU,
                        MAX_IMG_H_EMU,
                    );
                    out.push_str(&drawing_xml(doc_pr_id, rid, alt, cx, cy));
                    doc_pr_id += 1;
                }
                image_index += 1;
            }
            Block::Code(code) => {
                for line in code.lines() {
                    out.push_str(&format!(
                        "    <w:p><w:pPr><w:shd w:val=\"clear\" w:fill=\"F3F4F6\"/><w:spacing w:before=\"0\" w:after=\"40\"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/><w:sz w:val=\"18\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>\n",
                        xml::escape(line)
                    ));
                }
            }
            Block::Rule => {
                out.push_str("    <w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"D1D5DB\"/></w:pBdr></w:pPr></w:p>\n");
            }
        }
    }
    out.push_str("    ");
    out.push_str(sect_pr);
    out.push('\n');
    out
}

fn heading_xml(style_id: &str, inlines: &[Inline]) -> String {
    format!(
        "    <w:p><w:pPr><w:pStyle w:val=\"{}\"/></w:pPr>{}</w:p>\n",
        xml::escape(style_id),
        runs_xml(inlines)
    )
}

fn runs_xml(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for span in inlines {
        match span {
            Inline::Text(text) => {
                out.push_str(&format!(
                    "<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml::escape(text)
                ));
            }
            Inline::Bold(text) => {
                out.push_str(&format!(
                    "<w:r><w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml::escape(text)
                ));
            }
            Inline::Italic(text) => {
                out.push_str(&format!(
                    "<w:r><w:rPr><w:i/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml::escape(text)
                ));
            }
            Inline::Code(text) => {
                out.push_str(&format!(
                    "<w:r><w:rPr><w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/><w:sz w:val=\"19\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml::escape(text)
                ));
            }
            Inline::Link { text, url } => {
                let display = if text == url {
                    text.clone()
                } else {
                    format!("{text} ({url})")
                };
                out.push_str(&format!(
                    "<w:r><w:rPr><w:color w:val=\"1D4ED8\"/><w:u w:val=\"single\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    xml::escape(&display)
                ));
            }
        }
    }
    out
}

fn table_xml(headers: &[Vec<Inline>], rows: &[Vec<Vec<Inline>>]) -> String {
    let cols = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0))
        .max(1);
    let mut out = String::from(
        "    <w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D1D5DB\"/>\
         <w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D1D5DB\"/>\
         <w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D1D5DB\"/>\
         <w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D1D5DB\"/>\
         <w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E5E7EB\"/>\
         <w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E5E7EB\"/>\
         </w:tblBorders></w:tblPr>\n",
    );
    if !headers.is_empty() {
        out.push_str("      <w:tr><w:trPr><w:tblHeader/></w:trPr>");
        for col in 0..cols {
            let content = headers.get(col).map(|c| runs_xml(c)).unwrap_or_default();
            out.push_str(&format!(
                "<w:tc><w:tcPr><w:shd w:val=\"clear\" w:fill=\"F3F4F6\"/></w:tcPr><w:p><w:r><w:rPr><w:b/></w:rPr></w:r>{content}</w:p></w:tc>"
            ));
        }
        out.push_str("</w:tr>\n");
    }
    for row in rows {
        out.push_str("      <w:tr>");
        for col in 0..cols {
            let content = row.get(col).map(|c| runs_xml(c)).unwrap_or_default();
            out.push_str(&format!("<w:tc><w:p>{content}</w:p></w:tc>"));
        }
        out.push_str("</w:tr>\n");
    }
    out.push_str("    </w:tbl>\n");
    out
}

fn drawing_xml(id: u32, rid: &str, alt: &str, cx: u64, cy: u64) -> String {
    let descr = xml::escape(if alt.trim().is_empty() {
        "Diagram"
    } else {
        alt.trim()
    });
    format!(
        "    <w:p><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:drawing>\
         <wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
         <wp:extent cx=\"{cx}\" cy=\"{cy}\"/>\
         <wp:docPr id=\"{id}\" name=\"Image {id}\" descr=\"{descr}\"/>\
         <wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>\
         <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
         <pic:pic>\
         <pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"Image {id}\" descr=\"{descr}\"/><pic:cNvPicPr/></pic:nvPicPr>\
         <pic:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
         <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr>\
         </pic:pic>\
         </a:graphicData></a:graphic>\
         </wp:inline></w:drawing></w:r></w:p>\n"
    )
}

fn default_content_types() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>
"#
    .to_owned()
}

fn default_doc_rels() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>
"#
    .to_owned()
}

fn default_scaffold() -> BTreeMap<String, Vec<u8>> {
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>
"#;
    let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:pPr><w:spacing w:after="140" w:line="276" w:lineRule="auto"/></w:pPr>
    <w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:color w:val="1F2937"/><w:sz w:val="22"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:pPr><w:spacing w:before="280" w:after="140"/><w:keepNext/></w:pPr>
    <w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:b/><w:color w:val="111827"/><w:sz w:val="36"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:pPr><w:spacing w:before="240" w:after="100"/><w:keepNext/></w:pPr>
    <w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:b/><w:color w:val="111827"/><w:sz w:val="28"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading3">
    <w:name w:val="heading 3"/>
    <w:pPr><w:spacing w:before="200" w:after="80"/><w:keepNext/></w:pPr>
    <w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:b/><w:color w:val="374151"/><w:sz w:val="24"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading4">
    <w:name w:val="heading 4"/>
    <w:pPr><w:spacing w:before="160" w:after="60"/><w:keepNext/></w:pPr>
    <w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:b/><w:color w:val="374151"/><w:sz w:val="22"/></w:rPr>
  </w:style>
</w:styles>
"#;

    let mut entries = BTreeMap::new();
    entries.insert(
        "[Content_Types].xml".to_owned(),
        default_content_types().into_bytes(),
    );
    entries.insert("_rels/.rels".to_owned(), root_rels.as_bytes().to_vec());
    entries.insert(
        "word/_rels/document.xml.rels".to_owned(),
        default_doc_rels().into_bytes(),
    );
    entries.insert("word/styles.xml".to_owned(), styles.as_bytes().to_vec());
    entries
}
