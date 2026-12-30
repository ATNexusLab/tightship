//! Exporting the docs to PDF, Word, and slides.

#[allow(dead_code)]
mod common;

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use common::{Sandbox, assert_succeeds, run, stderr_of, stdout_of, with_stdin};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Builds a valid solid-color PNG of `width` x `height` with accurate CRCs so Typst and Office accept it.
fn valid_png(width: u32, height: u32) -> Vec<u8> {
    let mut row = Vec::with_capacity(1 + (width as usize) * 4);
    row.push(0); // filter type None
    for _ in 0..width {
        row.extend_from_slice(&[0x1D, 0x4E, 0xD8, 0xFF]); // blue RGBA
    }
    let mut raw = Vec::with_capacity(row.len() * (height as usize));
    for _ in 0..height {
        raw.extend_from_slice(&row);
    }
    let compressed = zlib_stored(&raw);

    let mut out = Vec::from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
    push_png_chunk(&mut out, b"IHDR", &ihdr);
    push_png_chunk(&mut out, b"IDAT", &compressed);
    push_png_chunk(&mut out, b"IEND", &[]);
    out
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01]; // zlib header (no compression)
    let len = u16::try_from(data.len()).expect("small test image");
    out.push(0x01); // final stored block
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(data);
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &byte in data {
        s1 = (s1 + u32::from(byte)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    let adler = (s2 << 16) | s1;
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn push_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    let len = u32::try_from(data.len()).expect("chunk fits u32");
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in kind.iter().chain(data.iter()) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn write_zip(path: &Path, entries: &[(&str, &str)]) {
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    let file = File::create(path).expect("zip file");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, body) in entries {
        writer.start_file(*name, options).expect("start entry");
        writer.write_all(body.as_bytes()).expect("write entry");
    }
    writer.finish().expect("finish zip");
}

fn read_zip_text(path: &Path, entry: &str) -> String {
    let file = File::open(path).expect("open zip");
    let mut archive = ZipArchive::new(file).expect("read zip");
    let mut item = archive.by_name(entry).expect("entry exists");
    let mut text = String::new();
    item.read_to_string(&mut text).expect("utf-8 entry");
    text
}

fn list_zip_entries(path: &Path) -> Vec<String> {
    let file = File::open(path).expect("open zip");
    let mut archive = ZipArchive::new(file).expect("read zip");
    (0..archive.len())
        .map(|i| {
            archive
                .by_index(i)
                .expect("entry")
                .name()
                .expect("utf-8 name")
                .into_owned()
        })
        .collect()
}

fn write_org_docx_template(path: &Path) {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
  <Override PartName="/word/header1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let doc_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/>
</Relationships>"#;

    let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:rPr><w:rFonts w:ascii="BrandSans" w:hAnsi="BrandSans"/><w:color w:val="1A2B3C"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Titulo1">
    <w:name w:val="heading 1"/>
    <w:rPr><w:rFonts w:ascii="BrandSans" w:hAnsi="BrandSans"/><w:color w:val="0055AA"/><w:b/></w:rPr>
  </w:style>
</w:styles>"#;

    let header = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:p><w:r><w:t>Secretaria Estadual — Documento Oficial</w:t></w:r></w:p>
</w:hdr>"#;

    let document = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p><w:r><w:t>Template placeholder</w:t></w:r></w:p>
    <w:sectPr>
      <w:headerReference w:type="default" r:id="rId2"/>
      <w:pgSz w:w="11906" w:h="16838"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/>
    </w:sectPr>
  </w:body>
</w:document>"#;

    write_zip(
        path,
        &[
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", root_rels),
            ("word/_rels/document.xml.rels", doc_rels),
            ("word/styles.xml", styles),
            ("word/header1.xml", header),
            ("word/document.xml", document),
        ],
    );
}

fn write_org_pptx_template(path: &Path) {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  <Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/slideLayouts/slideLayout2.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>
  <Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>
  <Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
</Relationships>"#;

    let pres_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="slideMasters/slideMaster1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/>
</Relationships>"#;

    let presentation = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>
  <p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst>
  <p:sldSz cx="12192000" cy="6858000"/>
  <p:notesSz cx="6858000" cy="9144000"/>
</p:presentation>"#;

    let master_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout2.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme" Target="../theme/theme1.xml"/>
</Relationships>"#;

    let master = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldMaster xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
  <p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
  <p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/><p:sldLayoutId id="2147483650" r:id="rId2"/></p:sldLayoutIdLst>
</p:sldMaster>"#;

    let layout_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster" Target="../slideMasters/slideMaster1.xml"/>
</Relationships>"#;

    let layout1 = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="title">
  <p:cSld name="Title Slide"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
</p:sldLayout>"#;

    let layout2 = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sldLayout xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" type="obj">
  <p:cSld name="Title and Content"><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
</p:sldLayout>"#;

    let theme = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="OrgTheme">
  <a:themeElements>
    <a:clrScheme name="OrgColors">
      <a:dk1><a:srgbClr val="0F172A"/></a:dk1>
      <a:lt1><a:srgbClr val="FFFFFF"/></a:lt1>
      <a:dk2><a:srgbClr val="1E293B"/></a:dk2>
      <a:lt2><a:srgbClr val="F8FAFC"/></a:lt2>
      <a:accent1><a:srgbClr val="0066CC"/></a:accent1>
      <a:accent2><a:srgbClr val="0EA5E9"/></a:accent2>
      <a:accent3><a:srgbClr val="10B981"/></a:accent3>
      <a:accent4><a:srgbClr val="F59E0B"/></a:accent4>
      <a:accent5><a:srgbClr val="EF4444"/></a:accent5>
      <a:accent6><a:srgbClr val="8B5CF6"/></a:accent6>
      <a:hlink><a:srgbClr val="0066CC"/></a:hlink>
      <a:folHlink><a:srgbClr val="6366F1"/></a:folHlink>
    </a:clrScheme>
    <a:fontScheme name="OrgFonts">
      <a:majorFont><a:latin typeface="OrgDisplay"/></a:majorFont>
      <a:minorFont><a:latin typeface="OrgBody"/></a:minorFont>
    </a:fontScheme>
    <a:fmtScheme name="OrgFmt"><a:fillStyleLst/><a:lnStyleLst/><a:effectStyleLst/><a:bgFillStyleLst/></a:fmtScheme>
  </a:themeElements>
</a:theme>"#;

    let old_slide = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>
</p:sld>"#;

    write_zip(
        path,
        &[
            ("[Content_Types].xml", content_types),
            ("_rels/.rels", root_rels),
            ("ppt/_rels/presentation.xml.rels", pres_rels),
            ("ppt/presentation.xml", presentation),
            ("ppt/slideMasters/_rels/slideMaster1.xml.rels", master_rels),
            ("ppt/slideMasters/slideMaster1.xml", master),
            ("ppt/slideLayouts/_rels/slideLayout1.xml.rels", layout_rels),
            ("ppt/slideLayouts/slideLayout1.xml", layout1),
            ("ppt/slideLayouts/_rels/slideLayout2.xml.rels", layout_rels),
            ("ppt/slideLayouts/slideLayout2.xml", layout2),
            ("ppt/theme/theme1.xml", theme),
            ("ppt/slides/slide1.xml", old_slide),
        ],
    );
}

#[test]
fn exports_markdown_to_pdf_with_image_and_page_previews() {
    let sandbox = Sandbox::new();
    let img = sandbox.path("doc/diagram.png");
    fs::create_dir_all(img.parent().expect("dir")).expect("dir");
    fs::write(&img, valid_png(40, 20)).expect("png");
    let input = sandbox.write(
        "doc/security.md",
        "---\ncovers:\n  - docs/system/architecture/README.md\n---\n\n\
         # Security Overview\n\n\
         Records stay **encrypted** in transit and at rest with `TLS 1.3`.\n\n\
         ## Controls\n\n\
         - Access requires institutional sign-in\n\
         - Backups run every night\n\n\
         | Control | Scope |\n\
         | --- | --- |\n\
         | Audit log | Every administrative action |\n\
         | Encryption | All stored records |\n\n\
         ![System context](diagram.png)\n",
    );
    let output_pdf = sandbox.path("exports/2026-12-14-secretary-security.pdf");
    let preview_dir = sandbox.path("preview");

    let mut command = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "pdf",
        "--input",
        input.to_str().expect("utf8"),
        "--output",
        output_pdf.to_str().expect("utf8"),
        "--title",
        "Security Overview",
        "--date",
        "2026-12-14",
        "--lang",
        "en",
        "--preview-dir",
        preview_dir.to_str().expect("utf8"),
    ]);
    let result = run(&mut command);
    assert_succeeds(&result);

    let pdf_bytes = fs::read(&output_pdf).expect("pdf written");
    assert!(pdf_bytes.starts_with(b"%PDF-"), "expected PDF header");
    assert!(pdf_bytes.len() > 500, "PDF should contain rendered content");

    let first_page = preview_dir.join("page-01.png");
    assert!(first_page.is_file(), "expected page-01.png preview");
    let png_bytes = fs::read(&first_page).expect("preview png");
    assert!(png_bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]));
    assert!(stdout_of(&result).contains("2026-12-14-secretary-security.pdf"));
}

#[test]
fn exports_pdf_using_a_typst_template_from_stdin() {
    let sandbox = Sandbox::new();
    let template = sandbox.write(
        "templates/org.typ",
        "#set page(paper: \"a4\", margin: 2cm, header: [Org Header])\n\
         #set text(size: 11pt)\n\
         $body$\n",
    );
    let output_pdf = sandbox.path("exports/templated.pdf");

    let mut command = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "pdf",
        "--template",
        template.to_str().expect("utf8"),
        "--output",
        output_pdf.to_str().expect("utf8"),
    ]);
    let result = with_stdin(
        &mut command,
        "# Overview\n\nPlain summary for the secretary.\n",
    );
    assert_succeeds(&result);

    let pdf_bytes = fs::read(&output_pdf).expect("pdf written");
    assert!(pdf_bytes.starts_with(b"%PDF-"));
}

#[test]
fn exports_word_with_an_organization_template_and_image() {
    let sandbox = Sandbox::new();
    let template = sandbox.path("docs/assets/templates/org.docx");
    write_org_docx_template(&template);

    let img = sandbox.path("work/context.png");
    fs::create_dir_all(img.parent().expect("dir")).expect("dir");
    fs::write(&img, valid_png(80, 40)).expect("png");
    let input = sandbox.write(
        "work/cut.md",
        "# Protecao de Dados\n\n\
         O sistema protege os **dados** de acesso indevido.\n\n\
         - Autenticacao por perfil\n\
         - Registro de auditoria\n\n\
         | Camada | Garantia |\n\
         | --- | --- |\n\
         | Rede | Criptografia em transito |\n\n\
         ![Contexto do sistema](context.png)\n",
    );
    let output_docx = sandbox.path("exports/2026-12-14-secretaria-seguranca.docx");

    let mut command = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "docx",
        "--input",
        input.to_str().expect("utf8"),
        "--template",
        template.to_str().expect("utf8"),
        "--output",
        output_docx.to_str().expect("utf8"),
    ]);
    let result = run(&mut command);
    assert_succeeds(&result);

    let entries = list_zip_entries(&output_docx);
    assert!(entries.iter().any(|e| e == "word/header1.xml"));
    assert!(
        entries
            .iter()
            .any(|e| e.starts_with("word/media/") && e.ends_with(".png"))
    );

    let header = read_zip_text(&output_docx, "word/header1.xml");
    assert!(header.contains("Secretaria Estadual"));

    let styles = read_zip_text(&output_docx, "word/styles.xml");
    assert!(styles.contains("BrandSans"));
    assert!(styles.contains("0055AA"));

    let document = read_zip_text(&output_docx, "word/document.xml");
    assert!(document.contains("Protecao de Dados"));
    assert!(
        document.contains("Titulo1"),
        "should map heading 1 to template styleId: {document}"
    );
    assert!(
        document.contains("w:headerReference"),
        "should preserve template section header"
    );
    assert!(
        document.contains("w:drawing"),
        "should embed the diagram image"
    );

    let rels = read_zip_text(&output_docx, "word/_rels/document.xml.rels");
    assert!(rels.contains("header1.xml"));
    assert!(rels.contains("media/"));

    let content_types = read_zip_text(&output_docx, "[Content_Types].xml");
    assert!(content_types.contains("Extension=\"png\""));
}

#[test]
fn exports_slides_with_an_organization_template_and_image() {
    let sandbox = Sandbox::new();
    let template = sandbox.path("docs/assets/templates/org.pptx");
    write_org_pptx_template(&template);

    let img = sandbox.path("work/context.png");
    fs::create_dir_all(img.parent().expect("dir")).expect("dir");
    fs::write(&img, valid_png(120, 60)).expect("png");
    let input = sandbox.write(
        "work/slides.md",
        "# Apresentacao Executiva\n\n\
         Visao geral para a secretaria.\n\n\
         ## Seguranca e Acesso\n\n\
         - Acesso por perfil aprovado\n\
         - Auditoria de cada operacao\n\n\
         ![Contexto do sistema](context.png)\n",
    );
    let output_pptx = sandbox.path("exports/2026-12-14-secretaria-seguranca.pptx");

    let mut command = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "pptx",
        "--input",
        input.to_str().expect("utf8"),
        "--template",
        template.to_str().expect("utf8"),
        "--output",
        output_pptx.to_str().expect("utf8"),
    ]);
    let result = run(&mut command);
    assert_succeeds(&result);

    let entries = list_zip_entries(&output_pptx);
    assert!(entries.iter().any(|e| e == "ppt/theme/theme1.xml"));
    assert!(entries.iter().any(|e| e == "ppt/slides/slide1.xml"));
    assert!(entries.iter().any(|e| e == "ppt/slides/slide2.xml"));
    assert!(
        entries
            .iter()
            .any(|e| e.starts_with("ppt/media/") && e.ends_with(".png"))
    );

    let theme = read_zip_text(&output_pptx, "ppt/theme/theme1.xml");
    assert!(theme.contains("OrgDisplay"));
    assert!(theme.contains("0066CC"));

    let slide1 = read_zip_text(&output_pptx, "ppt/slides/slide1.xml");
    assert!(slide1.contains("Apresentacao Executiva"));

    let slide2 = read_zip_text(&output_pptx, "ppt/slides/slide2.xml");
    assert!(slide2.contains("Seguranca e Acesso"));
    assert!(slide2.contains("Acesso por perfil aprovado"));
    assert!(slide2.contains("<p:pic>"), "slide 2 should embed the image");

    let slide2_rels = read_zip_text(&output_pptx, "ppt/slides/_rels/slide2.xml.rels");
    assert!(slide2_rels.contains("slideLayout2.xml"));
    assert!(slide2_rels.contains("../media/"));
}

#[test]
fn exports_word_and_slides_without_templates() {
    let sandbox = Sandbox::new();
    let docx_out = sandbox.path("exports/plain.docx");
    let pptx_out = sandbox.path("exports/plain.pptx");

    let md = "# Summary\n\n## Highlights\n\n- Point one\n- Point two\n";

    let mut docx_cmd = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "docx",
        "--output",
        docx_out.to_str().expect("utf8"),
    ]);
    assert_succeeds(&with_stdin(&mut docx_cmd, md));
    assert!(read_zip_text(&docx_out, "word/document.xml").contains("Point one"));

    let mut pptx_cmd = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "pptx",
        "--output",
        pptx_out.to_str().expect("utf8"),
    ]);
    assert_succeeds(&with_stdin(&mut pptx_cmd, md));
    assert!(read_zip_text(&pptx_out, "ppt/slides/slide2.xml").contains("Point two"));
}

#[test]
fn rejects_missing_template_wrong_extension_and_missing_image() {
    let sandbox = Sandbox::new();
    let out = sandbox.path("exports/fail.docx");

    let mut missing_tpl = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "docx",
        "--template",
        sandbox.path("gone.docx").to_str().expect("utf8"),
        "--output",
        out.to_str().expect("utf8"),
    ]);
    let res = with_stdin(&mut missing_tpl, "# Hi\n");
    assert_eq!(res.status.code(), Some(1));
    assert!(stderr_of(&res).contains("gone.docx"));
    assert!(!out.exists());

    let wrong = sandbox.write("tpl.pptx", "not a docx");
    let mut wrong_ext = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "docx",
        "--template",
        wrong.to_str().expect("utf8"),
        "--output",
        out.to_str().expect("utf8"),
    ]);
    let res = with_stdin(&mut wrong_ext, "# Hi\n");
    assert_eq!(res.status.code(), Some(1));
    assert!(stderr_of(&res).contains(".docx"));
    assert!(!out.exists());

    let mut missing_img = sandbox.tightship(&[
        "docs",
        "export",
        "--format",
        "pdf",
        "--output",
        sandbox.path("exports/fail.pdf").to_str().expect("utf8"),
    ]);
    let res = with_stdin(&mut missing_img, "# Hi\n\n![Missing](no-such.png)\n");
    assert_eq!(res.status.code(), Some(1));
    assert!(stderr_of(&res).contains("no-such.png"));
    assert!(!sandbox.path("exports/fail.pdf").exists());
}
