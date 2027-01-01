//! Compiles presentation Markdown to PDF and optional per-page PNG previews through embedded Typst.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use jiff::ZonedDateTime;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use typst_render::RenderOptions;

use super::markdown::{Block, Document, Inline, LoadedImage, plain_text};
use super::{ExportError, Metadata};

/// Exports `document` to PDF at `output`, and optionally writes `page-01.png`, ... into `preview_dir`.
///
/// # Errors
///
/// When template reading, Typst compilation, PDF writing, or PNG rendering fails.
pub(super) fn export(
    document: &Document,
    images: &[LoadedImage],
    metadata: &Metadata<'_>,
    template: Option<&Path>,
    output: &Path,
    preview_dir: Option<&Path>,
) -> Result<usize, ExportError> {
    let mut virtual_files = HashMap::new();
    for (index, image) in images.iter().enumerate() {
        let key = image_virtual_path(index, image.kind.extension());
        virtual_files.insert(key, Bytes::new(image.bytes.clone()));
    }

    let body = render_typst_body(document, images, metadata, template.is_some());
    let (source_text, template_root) = match template {
        Some(path) => {
            let text = fs::read_to_string(path)
                .map_err(|error| ExportError::TemplateIo(path.to_path_buf(), error))?;
            let combined = apply_template(&text, &body, metadata);
            let root = path.parent().map(Path::to_path_buf);
            (combined, root)
        }
        None => (wrap_default_layout(&body, metadata), None),
    };

    let world = ExportWorld::new(source_text, virtual_files, template_root, metadata.date);
    let warned = typst::compile::<PagedDocument>(&world);
    let paged = warned.output.map_err(|errors| {
        let message = errors
            .iter()
            .map(|diag| diag.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        ExportError::TypstCompile(message)
    })?;

    let pdf_bytes = typst_pdf::pdf(&paged, &PdfOptions::default()).map_err(|errors| {
        let message = errors
            .iter()
            .map(|diag| diag.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        ExportError::TypstCompile(message)
    })?;

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| ExportError::OutputIo(output.to_path_buf(), error))?;
    }
    fs::write(output, pdf_bytes)
        .map_err(|error| ExportError::OutputIo(output.to_path_buf(), error))?;

    let mut preview_count = 0usize;
    if let Some(dir) = preview_dir {
        fs::create_dir_all(dir).map_err(|error| ExportError::OutputIo(dir.to_path_buf(), error))?;
        let options = RenderOptions::default();
        for (index, page) in paged.pages().iter().enumerate() {
            let pixmap = typst_render::render(page, &options);
            let png = pixmap
                .encode_png()
                .map_err(|error| ExportError::TypstCompile(format!("png preview: {error}")))?;
            let file = dir.join(format!("page-{:02}.png", index + 1));
            fs::write(&file, png).map_err(|error| ExportError::OutputIo(file, error))?;
            preview_count += 1;
        }
    }

    Ok(preview_count)
}

fn image_virtual_path(index: usize, extension: &str) -> String {
    format!("assets/tightship-img-{index}.{extension}")
}

fn apply_template(template: &str, body: &str, metadata: &Metadata<'_>) -> String {
    if template.contains("$body$") {
        let mut out = template.replace("$body$", body);
        if let Some(title) = metadata.title {
            out = out.replace("$title$", &escape_markup(title));
        }
        if let Some(date) = metadata.date {
            out = out.replace("$date$", &escape_markup(date));
        }
        if let Some(lang) = metadata.lang {
            out = out.replace("$lang$", &escape_string(lang));
        }
        out
    } else {
        let mut out = String::new();
        if let Some(lang) = metadata.lang
            && !template.contains("lang:")
        {
            out.push_str(&format!("#set text(lang: \"{}\")\n", escape_string(lang)));
        }
        out.push_str(template);
        if !template.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(body);
        out
    }
}

fn wrap_default_layout(body: &str, metadata: &Metadata<'_>) -> String {
    let mut out = String::new();
    let title_str = metadata.title.map(escape_string).unwrap_or_default();
    let lang_rule = metadata
        .lang
        .map(|lang| format!(", lang: \"{}\"", escape_string(lang)))
        .unwrap_or_default();

    out.push_str("#set page(\n");
    out.push_str("  paper: \"a4\",\n");
    out.push_str("  margin: (x: 2.2cm, y: 2.4cm),\n");
    if !title_str.is_empty() {
        out.push_str(&format!(
            "  header: context if counter(page).get().first() > 1 {{ align(right, text(size: 8.5pt, fill: luma(120), \"{title_str}\")) }},\n"
        ));
    }
    out.push_str("  footer: context align(right, text(size: 8.5pt, fill: luma(120))[#counter(page).display(\"1 / 1\", both: true)]),\n");
    out.push_str(")\n");
    out.push_str(&format!(
        "#set text(font: \"Libertinus Serif\", size: 10.5pt, fill: luma(28){lang_rule})\n"
    ));
    out.push_str("#set par(leading: 0.65em, spacing: 0.9em)\n");
    out.push_str("#show heading.where(level: 1): it => block(above: 1.4em, below: 0.7em, text(size: 18pt, weight: \"bold\", fill: luma(17))[#it.body])\n");
    out.push_str("#show heading.where(level: 2): it => block(above: 1.3em, below: 0.55em, text(size: 13.5pt, weight: \"bold\", fill: luma(25))[#it.body])\n");
    out.push_str("#show heading.where(level: 3): it => block(above: 1.0em, below: 0.45em, text(size: 11.5pt, weight: \"semibold\", fill: luma(35))[#it.body])\n");
    out.push_str("#show raw.where(block: false): it => box(fill: luma(244), inset: (x: 3pt, y: 1pt), radius: 2pt, text(font: \"DejaVu Sans Mono\", size: 9pt, it))\n");
    out.push_str("#show raw.where(block: true): it => block(width: 100%, fill: luma(246), stroke: 0.5pt + luma(220), inset: 8pt, radius: 3pt, text(font: \"DejaVu Sans Mono\", size: 8.5pt, it))\n\n");

    if let Some(title) = metadata.title {
        let starts_with_same_h1 = matches!(
            body.lines().find(|l| !l.trim().is_empty()),
            Some(first) if first.starts_with("= ")
        );
        if !starts_with_same_h1 {
            out.push_str(&format!(
                "#text(size: 20pt, weight: \"bold\", fill: luma(17))[{}]\n",
                escape_markup(title)
            ));
            if let Some(date) = metadata.date {
                out.push_str(&format!(
                    "#v(0.2em)\n#text(size: 9.5pt, fill: luma(110))[{}]\n",
                    escape_markup(date)
                ));
            }
            out.push_str(
                "#v(0.6em)\n#line(length: 100%, stroke: 0.6pt + luma(210))\n#v(0.8em)\n\n",
            );
        } else if let Some(date) = metadata.date {
            out.push_str(&format!(
                "#align(right, text(size: 9pt, fill: luma(110))[{}])\n\n",
                escape_markup(date)
            ));
        }
    } else if let Some(date) = metadata.date {
        out.push_str(&format!(
            "#align(right, text(size: 9pt, fill: luma(110))[{}])\n\n",
            escape_markup(date)
        ));
    }

    out.push_str(body);
    out
}

fn render_typst_body(
    document: &Document,
    images: &[LoadedImage],
    metadata: &Metadata<'_>,
    has_template: bool,
) -> String {
    let mut out = String::new();
    if has_template
        && let Some(title) = metadata.title
        && !matches!(
            document.blocks.first(),
            Some(Block::Heading { level: 1, .. })
        )
    {
        out.push_str(&format!("= {}\n\n", escape_markup(title)));
    }
    let mut image_index = 0usize;
    for block in &document.blocks {
        match block {
            Block::Heading { level, inlines } => {
                let prefix = "=".repeat(usize::from((*level).clamp(1, 4)));
                out.push_str(&format!("{prefix} {}\n\n", render_inlines(inlines)));
            }
            Block::Paragraph(inlines) => {
                out.push_str(&format!("{}\n\n", render_inlines(inlines)));
            }
            Block::BulletList(items) => {
                for item in items {
                    out.push_str(&format!("- {}\n", render_inlines(item)));
                }
                out.push('\n');
            }
            Block::OrderedList(items) => {
                for item in items {
                    out.push_str(&format!("+ {}\n", render_inlines(item)));
                }
                out.push('\n');
            }
            Block::Table { headers, rows } => {
                let cols = headers
                    .len()
                    .max(rows.iter().map(Vec::len).max().unwrap_or(0))
                    .max(1);
                out.push_str(&format!(
                    "#table(\n  columns: {cols},\n  stroke: 0.5pt + luma(210),\n  inset: 6pt,\n  fill: (_, y) => if y == 0 {{ luma(242) }},\n"
                ));
                if !headers.is_empty() {
                    out.push_str("  table.header(\n");
                    for col in 0..cols {
                        let cell = headers
                            .get(col)
                            .map(|spans| render_inlines(spans))
                            .unwrap_or_default();
                        out.push_str(&format!("    [*{}*],\n", cell.trim()));
                    }
                    out.push_str("  ),\n");
                }
                for row in rows {
                    for col in 0..cols {
                        let cell = row
                            .get(col)
                            .map(|spans| render_inlines(spans))
                            .unwrap_or_default();
                        out.push_str(&format!("  [{}],\n", cell.trim()));
                    }
                }
                out.push_str(")\n\n");
            }
            Block::Image { alt, .. } => {
                if let Some(loaded) = images.get(image_index) {
                    let vpath = image_virtual_path(image_index, loaded.kind.extension());
                    if alt.trim().is_empty() {
                        out.push_str(&format!(
                            "#align(center, image(\"{}\", width: 95%))\n\n",
                            escape_string(&vpath)
                        ));
                    } else {
                        out.push_str(&format!(
                            "#figure(image(\"{}\", width: 95%), caption: [{}])\n\n",
                            escape_string(&vpath),
                            escape_markup(alt.trim())
                        ));
                    }
                }
                image_index += 1;
            }
            Block::Code(code) => {
                let ticks = longest_backtick_run(code).max(2) + 1;
                let fence = "`".repeat(ticks);
                out.push_str(&format!("{fence}\n{code}\n{fence}\n\n"));
            }
            Block::Rule => {
                out.push_str("#line(length: 100%, stroke: 0.5pt + luma(200))\n\n");
            }
        }
    }
    let _ = plain_text;
    out
}

fn render_inlines(spans: &[Inline]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            Inline::Text(text) => out.push_str(&escape_markup(text)),
            Inline::Bold(text) => out.push_str(&format!("#strong[{}]", escape_markup(text))),
            Inline::Italic(text) => out.push_str(&format!("#emph[{}]", escape_markup(text))),
            Inline::Code(code) => {
                let ticks = longest_backtick_run(code) + 1;
                let fence = "`".repeat(ticks);
                let pad = if code.starts_with('`') || code.ends_with('`') {
                    " "
                } else {
                    ""
                };
                out.push_str(&format!("{fence}{pad}{code}{pad}{fence}"));
            }
            Inline::Link { text, url } => {
                out.push_str(&format!(
                    "#link(\"{}\")[{}]",
                    escape_string(url),
                    escape_markup(text)
                ));
            }
        }
    }
    out
}

fn escape_markup(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(
            ch,
            '\\' | '#'
                | '$'
                | '*'
                | '_'
                | '<'
                | '>'
                | '@'
                | '`'
                | '['
                | ']'
                | '~'
                | '='
                | '/'
                | '+'
                | '-'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

fn escape_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn longest_backtick_run(text: &str) -> usize {
    let mut max_run = 0;
    let mut current = 0;
    for ch in text.chars() {
        if ch == '`' {
            current += 1;
            max_run = max_run.max(current);
        } else {
            current = 0;
        }
    }
    max_run
}

struct ExportWorld {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main_id: FileId,
    main_source: Source,
    virtual_files: HashMap<String, Bytes>,
    template_root: Option<PathBuf>,
    today: Option<Datetime>,
}

impl ExportWorld {
    fn new(
        source_text: String,
        virtual_files: HashMap<String, Bytes>,
        template_root: Option<PathBuf>,
        date: Option<&str>,
    ) -> Self {
        let mut book = FontBook::new();
        let mut fonts = Vec::new();
        for data in typst_assets::fonts() {
            for font in Font::iter(Bytes::new(data)) {
                book.push(font.info().clone());
                fonts.push(font);
            }
        }
        let main_path = VirtualPath::new("main.typ").expect("valid virtual path");
        let main_id = FileId::new(RootedPath::new(VirtualRoot::Project, main_path));
        let main_source = Source::new(main_id, source_text);
        let today = parse_date(date).or_else(current_date);

        Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(book),
            fonts,
            main_id,
            main_source,
            virtual_files,
            template_root,
            today,
        }
    }
}

fn parse_date(date: Option<&str>) -> Option<Datetime> {
    let parts: Vec<&str> = date?.split('-').collect();
    if parts.len() != 3 {
        return None;
    }
    let year: i32 = parts[0].parse().ok()?;
    let month: u8 = parts[1].parse().ok()?;
    let day: u8 = parts[2].parse().ok()?;
    Datetime::from_ymd(year, month, day)
}

fn current_date() -> Option<Datetime> {
    let now = ZonedDateTime::now();
    let date = now.date();
    Datetime::from_ymd(
        i32::from(date.year()),
        u8::try_from(date.month()).ok()?,
        u8::try_from(date.day()).ok()?,
    )
}

impl World for ExportWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main_id
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main_id {
            return Ok(self.main_source.clone());
        }
        let bytes = self.file(id)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| FileError::InvalidUtf8)?;
        Ok(Source::new(id, text.to_owned()))
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.main_id {
            return Ok(Bytes::from_string(self.main_source.text().to_owned()));
        }
        let rel = id.vpath().get_without_slash();
        if let Some(bytes) = self.virtual_files.get(rel) {
            return Ok(bytes.clone());
        }
        if let Some(root) = &self.template_root {
            let realized = id
                .vpath()
                .realize(root)
                .map_err(|_| FileError::AccessDenied)?;
            let data = fs::read(&realized).map_err(|error| FileError::from_io(error, &realized))?;
            return Ok(Bytes::new(data));
        }
        Err(FileError::NotFound(PathBuf::from(rel)))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        self.today
    }
}
