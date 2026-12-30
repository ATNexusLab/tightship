//! Generates OOXML PowerPoint (`.pptx`) slides from presentation Markdown, with optional templates.

use std::collections::BTreeMap;
use std::path::Path;

use super::markdown::{Block, Document, ImageKind, Inline, LoadedImage, plain_text};
use super::xml;
use super::{ExportError, Metadata};

const SLIDE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";
const LAYOUT_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout";
const IMAGE_REL_TYPE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const SLIDE_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.slide+xml";

/// Default 16:9 widescreen dimensions in EMU (13.333 in x 7.5 in).
const DEFAULT_SLIDE_W: u64 = 12_192_000;
const DEFAULT_SLIDE_H: u64 = 6_858_000;

struct Slide {
    is_title: bool,
    title: String,
    subtitle: Vec<String>,
    bullets: Vec<String>,
    image: Option<usize>,
}

/// Exports `document` to a `.pptx` deck at `output`, preserving `template`'s masters and theme.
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
            return Err(ExportError::RasterImageRequired("pptx"));
        }
    }

    let mut entries = match template {
        Some(path) => xml::read_package(path)?,
        None => default_scaffold(),
    };

    let slides = build_slides(document, metadata);
    let (slide_w, slide_h) = read_slide_size(&entries);
    let (title_layout, content_layout) = detect_layouts(&entries);

    // Drop any sample slides from the template before adding generated slides.
    entries.retain(|name, _| {
        !(name.starts_with("ppt/slides/slide")
            && (name.ends_with(".xml") || name.ends_with(".rels")))
            && !name.starts_with("ppt/slides/_rels/slide")
    });

    let mut content_types = entries
        .get("[Content_Types].xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(strip_slide_overrides)
        .unwrap_or_else(default_content_types);

    let mut pres_rels = entries
        .get("ppt/_rels/presentation.xml.rels")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(strip_slide_relationships)
        .unwrap_or_else(default_pres_rels);

    let mut pres_xml = entries
        .get("ppt/presentation.xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(str::to_owned)
        .unwrap_or_else(default_presentation_xml);

    // Store all images under ppt/media/.
    let mut media_names = Vec::with_capacity(images.len());
    for (index, image) in images.iter().enumerate() {
        let ext = image.kind.extension();
        let name = format!("tightship-img-{index}.{ext}");
        entries.insert(format!("ppt/media/{name}"), image.bytes.clone());
        content_types =
            xml::ensure_default_content_type(&content_types, ext, image.kind.content_type());
        media_names.push(name);
    }

    let first_pres_rid = xml::next_rel_id(&pres_rels);
    let mut slide_id_entries = String::new();

    for (rid_num, (index, slide)) in (first_pres_rid..).zip(slides.iter().enumerate()) {
        let num = index + 1;
        let layout_file = if slide.is_title {
            &title_layout
        } else {
            &content_layout
        };
        let pres_rid = format!("rId{rid_num}");

        pres_rels = xml::append_relationship(
            &pres_rels,
            &pres_rid,
            SLIDE_REL_TYPE,
            &format!("slides/slide{num}.xml"),
        );
        content_types = xml::ensure_override_content_type(
            &content_types,
            &format!("/ppt/slides/slide{num}.xml"),
            SLIDE_CONTENT_TYPE,
        );
        slide_id_entries.push_str(&format!(
            "<p:sldId id=\"{}\" r:id=\"{}\"/>",
            256 + u32::try_from(index).unwrap_or(0),
            pres_rid
        ));

        let mut slide_rels = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
             <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
               <Relationship Id=\"rId1\" Type=\"{LAYOUT_REL_TYPE}\" Target=\"../slideLayouts/{layout_file}\"/>\n"
        );
        let img_rid = if let Some(img_idx) = slide.image {
            if let Some(media) = media_names.get(img_idx) {
                slide_rels.push_str(&format!(
                    "  <Relationship Id=\"rId2\" Type=\"{IMAGE_REL_TYPE}\" Target=\"../media/{media}\"/>\n"
                ));
                Some(("rId2", &images[img_idx]))
            } else {
                None
            }
        } else {
            None
        };
        slide_rels.push_str("</Relationships>\n");

        let slide_xml = render_slide(slide, img_rid, slide_w, slide_h);
        entries.insert(format!("ppt/slides/slide{num}.xml"), slide_xml.into_bytes());
        entries.insert(
            format!("ppt/slides/_rels/slide{num}.xml.rels"),
            slide_rels.into_bytes(),
        );
    }

    pres_xml = replace_slide_id_list(&pres_xml, &slide_id_entries);
    entries.insert("ppt/presentation.xml".to_owned(), pres_xml.into_bytes());
    entries.insert(
        "ppt/_rels/presentation.xml.rels".to_owned(),
        pres_rels.into_bytes(),
    );
    entries.insert("[Content_Types].xml".to_owned(), content_types.into_bytes());

    xml::write_package(output, &entries)
}

fn build_slides(document: &Document, metadata: &Metadata<'_>) -> Vec<Slide> {
    let mut slides: Vec<Slide> = Vec::new();
    let mut image_index = 0usize;

    for block in &document.blocks {
        match block {
            Block::Heading { level: 1, inlines } => {
                let mut subtitle = Vec::new();
                if slides.is_empty()
                    && let Some(date) = metadata.date
                {
                    subtitle.push(date.to_owned());
                }
                slides.push(Slide {
                    is_title: true,
                    title: plain_text(inlines),
                    subtitle,
                    bullets: Vec::new(),
                    image: None,
                });
            }
            Block::Heading { level: 2, inlines } => {
                slides.push(Slide {
                    is_title: false,
                    title: plain_text(inlines),
                    subtitle: Vec::new(),
                    bullets: Vec::new(),
                    image: None,
                });
            }
            Block::Heading { inlines, .. } => {
                let slide = ensure_content_slide(&mut slides, metadata);
                slide.bullets.push(plain_text(inlines));
            }
            Block::Paragraph(inlines) => {
                let text = plain_text(inlines);
                if text.trim().is_empty() {
                    continue;
                }
                if let Some(last) = slides.last_mut()
                    && last.is_title
                    && last.bullets.is_empty()
                    && last.image.is_none()
                {
                    last.subtitle.insert(0, text);
                } else {
                    let slide = ensure_content_slide(&mut slides, metadata);
                    slide.bullets.push(text);
                }
            }
            Block::BulletList(items) | Block::OrderedList(items) => {
                let slide = ensure_content_slide(&mut slides, metadata);
                for item in items {
                    slide.bullets.push(plain_text(item));
                }
            }
            Block::Table { headers, rows } => {
                let slide = ensure_content_slide(&mut slides, metadata);
                for row in rows {
                    let line = row
                        .iter()
                        .enumerate()
                        .map(|(idx, cell)| {
                            let val = plain_text(cell);
                            if idx == 0 {
                                val
                            } else if let Some(header) = headers.get(idx) {
                                format!("{}: {val}", plain_text(header))
                            } else {
                                val
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" — ");
                    if !line.trim().is_empty() {
                        slide.bullets.push(line);
                    }
                }
            }
            Block::Image { alt, .. } => {
                let current_idx = image_index;
                image_index += 1;
                if let Some(last) = slides.last_mut()
                    && !last.is_title
                    && last.image.is_none()
                {
                    last.image = Some(current_idx);
                } else {
                    let title = if alt.trim().is_empty() {
                        slides
                            .last()
                            .map(|s| s.title.clone())
                            .unwrap_or_else(|| metadata.title.unwrap_or("Diagram").to_owned())
                    } else {
                        alt.trim().to_owned()
                    };
                    slides.push(Slide {
                        is_title: false,
                        title,
                        subtitle: Vec::new(),
                        bullets: Vec::new(),
                        image: Some(current_idx),
                    });
                }
            }
            Block::Code(code) => {
                let slide = ensure_content_slide(&mut slides, metadata);
                for line in code.lines().take(8) {
                    if !line.trim().is_empty() {
                        slide.bullets.push(line.trim().to_owned());
                    }
                }
            }
            Block::Rule => {}
        }
    }

    if slides.is_empty() {
        slides.push(Slide {
            is_title: true,
            title: metadata.title.unwrap_or("Presentation").to_owned(),
            subtitle: metadata.date.into_iter().map(str::to_owned).collect(),
            bullets: Vec::new(),
            image: None,
        });
    }

    let _ = Inline::Text;
    slides
}

fn ensure_content_slide<'a>(slides: &'a mut Vec<Slide>, metadata: &Metadata<'_>) -> &'a mut Slide {
    let needs_new = slides.last().is_none_or(|slide| slide.is_title);
    if needs_new {
        slides.push(Slide {
            is_title: false,
            title: metadata.title.unwrap_or("Overview").to_owned(),
            subtitle: Vec::new(),
            bullets: Vec::new(),
            image: None,
        });
    }
    slides.last_mut().expect("at least one slide")
}

fn read_slide_size(entries: &BTreeMap<String, Vec<u8>>) -> (u64, u64) {
    let Some(xml_text) = entries
        .get("ppt/presentation.xml")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
    else {
        return (DEFAULT_SLIDE_W, DEFAULT_SLIDE_H);
    };
    let Some(start) = xml_text.find("<p:sldSz ") else {
        return (DEFAULT_SLIDE_W, DEFAULT_SLIDE_H);
    };
    let Some(end) = xml_text[start..].find('>') else {
        return (DEFAULT_SLIDE_W, DEFAULT_SLIDE_H);
    };
    let tag = &xml_text[start..start + end];
    let cx = xml::attr(tag, "cx")
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SLIDE_W);
    let cy = xml::attr(tag, "cy")
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_SLIDE_H);
    (cx, cy)
}

fn detect_layouts(entries: &BTreeMap<String, Vec<u8>>) -> (String, String) {
    let mut layouts: Vec<(String, Option<String>)> = entries
        .iter()
        .filter_map(|(path, bytes)| {
            let file = path.strip_prefix("ppt/slideLayouts/")?;
            if !file.ends_with(".xml") || file.contains('/') {
                return None;
            }
            let text = std::str::from_utf8(bytes).ok().unwrap_or("");
            let kind = text
                .find("<p:sldLayout ")
                .and_then(|s| text[s..].find('>').map(|e| &text[s..s + e]))
                .and_then(|tag| xml::attr(tag, "type"))
                .map(str::to_owned);
            Some((file.to_owned(), kind))
        })
        .collect();
    layouts.sort_by(|a, b| a.0.cmp(&b.0));

    let title = layouts
        .iter()
        .find(|(_, kind)| kind.as_deref() == Some("title"))
        .or_else(|| layouts.first())
        .map(|(file, _)| file.clone())
        .unwrap_or_else(|| "slideLayout1.xml".to_owned());

    let content = layouts
        .iter()
        .find(|(_, kind)| matches!(kind.as_deref(), Some("obj" | "tx" | "twoObj")))
        .or_else(|| layouts.get(1))
        .or_else(|| layouts.first())
        .map(|(file, _)| file.clone())
        .unwrap_or_else(|| title.clone());

    (title, content)
}

fn render_slide(
    slide: &Slide,
    image: Option<(&str, &LoadedImage)>,
    slide_w: u64,
    slide_h: u64,
) -> String {
    let margin_x = slide_w / 16;
    let content_w = slide_w - margin_x * 2;
    let mut shapes = String::new();

    if slide.is_title {
        let title_y = slide_h * 30 / 100;
        let title_h = slide_h * 22 / 100;
        shapes.push_str(&text_shape(
            2,
            "Title",
            Some("ctrTitle"),
            margin_x,
            title_y,
            content_w,
            title_h,
            &[(slide.title.as_str(), 4000, true, false)],
        ));
        if !slide.subtitle.is_empty() {
            let sub_y = title_y + title_h + slide_h / 25;
            let sub_h = slide_h * 22 / 100;
            let lines: Vec<(&str, u32, bool, bool)> = slide
                .subtitle
                .iter()
                .map(|line| (line.as_str(), 2000, false, false))
                .collect();
            shapes.push_str(&text_shape(
                3,
                "Subtitle",
                Some("subTitle"),
                margin_x,
                sub_y,
                content_w,
                sub_h,
                &lines,
            ));
        }
    } else {
        let title_y = slide_h * 6 / 100;
        let title_h = slide_h * 13 / 100;
        shapes.push_str(&text_shape(
            2,
            "Title",
            Some("title"),
            margin_x,
            title_y,
            content_w,
            title_h,
            &[(slide.title.as_str(), 2800, true, false)],
        ));

        let body_y = title_y + title_h + slide_h * 4 / 100;
        let body_h = slide_h - body_y - slide_h * 8 / 100;

        match (slide.bullets.is_empty(), image) {
            (false, None) => {
                let lines: Vec<(&str, u32, bool, bool)> = slide
                    .bullets
                    .iter()
                    .map(|b| (b.as_str(), 1800, false, true))
                    .collect();
                shapes.push_str(&text_shape(
                    3,
                    "Content",
                    Some("body"),
                    margin_x,
                    body_y,
                    content_w,
                    body_h,
                    &lines,
                ));
            }
            (false, Some((rid, loaded))) => {
                let gap = slide_w / 32;
                let left_w = (content_w - gap) * 46 / 100;
                let right_w = content_w - gap - left_w;
                let lines: Vec<(&str, u32, bool, bool)> = slide
                    .bullets
                    .iter()
                    .map(|b| (b.as_str(), 1600, false, true))
                    .collect();
                shapes.push_str(&text_shape(
                    3,
                    "Content",
                    Some("body"),
                    margin_x,
                    body_y,
                    left_w,
                    body_h,
                    &lines,
                ));
                let (cx, cy) = xml::fit_emu(loaded.width_px, loaded.height_px, right_w, body_h);
                let pic_x = margin_x + left_w + gap + (right_w - cx) / 2;
                let pic_y = body_y + (body_h - cy) / 2;
                shapes.push_str(&picture_xml(4, rid, &slide.title, pic_x, pic_y, cx, cy));
            }
            (true, Some((rid, loaded))) => {
                let (cx, cy) = xml::fit_emu(loaded.width_px, loaded.height_px, content_w, body_h);
                let pic_x = margin_x + (content_w - cx) / 2;
                let pic_y = body_y + (body_h - cy) / 2;
                shapes.push_str(&picture_xml(3, rid, &slide.title, pic_x, pic_y, cx, cy));
            }
            (true, None) => {}
        }
    }

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
           <p:cSld>\n\
             <p:spTree>\n\
               <p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\n\
               <p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>\n\
         {shapes}\
             </p:spTree>\n\
           </p:cSld>\n\
           <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>\n\
         </p:sld>\n"
    )
}

#[allow(clippy::too_many_arguments)]
fn text_shape(
    id: u32,
    name: &str,
    placeholder: Option<&str>,
    x: u64,
    y: u64,
    cx: u64,
    cy: u64,
    lines: &[(&str, u32, bool, bool)],
) -> String {
    let ph = placeholder
        .map(|kind| format!("<p:ph type=\"{kind}\"/>"))
        .unwrap_or_default();
    let mut paragraphs = String::new();
    for &(text, size_hundredths, bold, bullet) in lines {
        let ppr = if bullet {
            "<a:pPr marL=\"285750\" indent=\"-228600\"><a:spcAft><a:spcPts val=\"1000\"/></a:spcAft><a:buChar char=\"•\"/></a:pPr>"
        } else {
            "<a:pPr><a:spcAft><a:spcPts val=\"800\"/></a:spcAft></a:pPr>"
        };
        let bold_attr = if bold { " b=\"1\"" } else { "" };
        paragraphs.push_str(&format!(
            "<a:p>{ppr}<a:r><a:rPr sz=\"{size_hundredths}\"{bold_attr} dirty=\"0\"/><a:t>{}</a:t></a:r></a:p>",
            xml::escape(text)
        ));
    }
    format!(
        "      <p:sp>\n\
                 <p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr>{ph}</p:nvPr></p:nvSpPr>\n\
                 <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr>\n\
                 <p:txBody><a:bodyPr wrap=\"square\"/><a:lstStyle/>{paragraphs}</p:txBody>\n\
               </p:sp>\n"
    )
}

fn picture_xml(id: u32, rid: &str, descr: &str, x: u64, y: u64, cx: u64, cy: u64) -> String {
    let descr = xml::escape(descr);
    format!(
        "      <p:pic>\n\
                 <p:nvPicPr><p:cNvPr id=\"{id}\" name=\"Image {id}\" descr=\"{descr}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>\n\
                 <p:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>\n\
                 <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr>\n\
               </p:pic>\n"
    )
}

fn strip_slide_overrides(xml_text: &str) -> String {
    strip_tags_containing(xml_text, "<Override ", "/ppt/slides/slide")
}

fn strip_slide_relationships(xml_text: &str) -> String {
    strip_tags_containing(xml_text, "<Relationship ", "Target=\"slides/slide")
}

fn strip_tags_containing(xml_text: &str, tag_prefix: &str, needle: &str) -> String {
    let mut out = String::with_capacity(xml_text.len());
    let mut rest = xml_text;
    while let Some(pos) = rest.find(tag_prefix) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos..];
        let Some(end) = after.find("/>") else {
            out.push_str(after);
            return out;
        };
        let tag = &after[..end + 2];
        if !tag.contains(needle) {
            out.push_str(tag);
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

fn replace_slide_id_list(pres_xml: &str, items: &str) -> String {
    let replacement = format!("<p:sldIdLst>{items}</p:sldIdLst>");
    if let Some(start) = pres_xml.find("<p:sldIdLst") {
        if let Some(close) = pres_xml[start..].find("</p:sldIdLst>") {
            let end = start + close + "</p:sldIdLst>".len();
            return format!("{}{replacement}{}", &pres_xml[..start], &pres_xml[end..]);
        }
        if let Some(self_close) = pres_xml[start..].find("/>") {
            let end = start + self_close + 2;
            return format!("{}{replacement}{}", &pres_xml[..start], &pres_xml[end..]);
        }
    }
    xml::insert_before_closing_tag(pres_xml, "</p:presentation>", &format!("  {replacement}\n"))
}

fn default_content_types() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout2.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
</Types>
"#
    .to_owned()
}

fn default_pres_rels() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>
</Relationships>
"#
    .to_owned()
}

fn default_presentation_xml() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst/>
  <p:sldSz cx="{DEFAULT_SLIDE_W}" cy="{DEFAULT_SLIDE_H}"/>
  <p:notesSz cx="6858000" cy="9144000"/>
</p:presentation>
"#
    )
}

fn default_scaffold() -> BTreeMap<String, Vec<u8>> {
    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
</Relationships>
"#;
    let master_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout2.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>
"#;
    let master = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:bg><p:bgPr><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>
    <p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree>
  </p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/><p:sldLayoutId id="2147483650" r:id="rId2"/></p:sldLayoutIdLst>
</p:sldMaster>
"#;
    let layout_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>
"#;
    let layout1 = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="title">
  <p:cSld name="Title Slide"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sldLayout>
"#;
    let layout2 = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="obj">
  <p:cSld name="Title and Content"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
  <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>
</p:sldLayout>
"#;
    let theme = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Tightship">
  <a:themeElements>
    <a:clrScheme name="Tightship">
      <a:dk1><a:srgbClr val="111827"/></a:dk1>
      <a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>
      <a:dk2><a:srgbClr val="374151"/></a:dk2>
      <a:lt2><a:srgbClr val="F3F4F6"/></a:lt2>
      <a:accent1><a:srgbClr val="1D4ED8"/></a:accent1>
      <a:accent2><a:srgbClr val="0284C7"/></a:accent2>
      <a:accent3><a:srgbClr val="059669"/></a:accent3>
      <a:accent4><a:srgbClr val="D97706"/></a:accent4>
      <a:accent5><a:srgbClr val="DC2626"/></a:accent5>
      <a:accent6><a:srgbClr val="7C3AED"/></a:accent6>
      <a:hlink><a:srgbClr val="1D4ED8"/></a:hlink>
      <a:folHlink><a:srgbClr val="6D28D9"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="Tightship">
      <a:majorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont>
      <a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="Tightship">
      <a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst>
      <a:lnStyleLst><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst>
      <a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>
      <a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst>
    </a:fmtScheme>
  </a:themeElements>
</a:theme>
"#;

    let mut entries = BTreeMap::new();
    entries.insert(
        "[Content_Types].xml".to_owned(),
        default_content_types().into_bytes(),
    );
    entries.insert("_rels/.rels".to_owned(), root_rels.as_bytes().to_vec());
    entries.insert(
        "ppt/_rels/presentation.xml.rels".to_owned(),
        default_pres_rels().into_bytes(),
    );
    entries.insert(
        "ppt/presentation.xml".to_owned(),
        default_presentation_xml().into_bytes(),
    );
    entries.insert(
        "ppt/slideMasters/_rels/slideMaster1.xml.rels".to_owned(),
        master_rels.as_bytes().to_vec(),
    );
    entries.insert(
        "ppt/slideMasters/slideMaster1.xml".to_owned(),
        master.as_bytes().to_vec(),
    );
    entries.insert(
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels".to_owned(),
        layout_rels.as_bytes().to_vec(),
    );
    entries.insert(
        "ppt/slideLayouts/slideLayout1.xml".to_owned(),
        layout1.as_bytes().to_vec(),
    );
    entries.insert(
        "ppt/slideLayouts/_rels/slideLayout2.xml.rels".to_owned(),
        layout_rels.as_bytes().to_vec(),
    );
    entries.insert(
        "ppt/slideLayouts/slideLayout2.xml".to_owned(),
        layout2.as_bytes().to_vec(),
    );
    entries.insert("ppt/theme/theme1.xml".to_owned(), theme.as_bytes().to_vec());
    entries
}
