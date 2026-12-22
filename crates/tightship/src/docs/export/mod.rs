//! Exports presentation Markdown to PDF, Word (`.docx`), or slides (`.pptx`).

mod docx;
mod markdown;
mod pdf;
mod pptx;
mod xml;

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

use markdown::Block;

/// Target format for `tightship docs export`.
#[derive(Debug, Copy, Clone, Eq, PartialEq, ValueEnum)]
pub(crate) enum Format {
    Pdf,
    Docx,
    Pptx,
}

impl Format {
    const fn template_extension(self) -> &'static str {
        match self {
            Self::Pdf => "typ",
            Self::Docx => "docx",
            Self::Pptx => "pptx",
        }
    }
}

/// Command-line flags for `tightship docs export`.
#[derive(Debug, Args)]
pub(crate) struct ExportArguments {
    /// Output format: pdf, docx, or pptx
    #[arg(long, value_enum)]
    pub format: Format,
    /// Destination file path
    #[arg(long, value_name = "file")]
    pub output: PathBuf,
    /// Source Markdown file (reads UTF-8 from stdin when omitted)
    #[arg(long, value_name = "file")]
    pub input: Option<PathBuf>,
    /// Optional organization template (.typ for PDF, .docx for Word, .pptx for slides)
    #[arg(long, value_name = "file")]
    pub template: Option<PathBuf>,
    /// Optional document title
    #[arg(long)]
    pub title: Option<String>,
    /// Optional date (YYYY-MM-DD)
    #[arg(long)]
    pub date: Option<String>,
    /// Optional language code (for example en or pt)
    #[arg(long)]
    pub lang: Option<String>,
    /// Directory where PDF pages are also rendered as page-01.png, page-02.png, ...
    #[arg(long, value_name = "dir")]
    pub preview_dir: Option<PathBuf>,
}

/// What a successful export wrote.
pub(crate) struct ExportSummary {
    pub output: PathBuf,
    pub preview_pages: usize,
}

/// Optional metadata passed to each format renderer.
pub(super) struct Metadata<'a> {
    pub title: Option<&'a str>,
    pub date: Option<&'a str>,
    pub lang: Option<&'a str>,
}

/// Errors produced by `tightship docs export`.
#[derive(Debug)]
pub(crate) enum ExportError {
    InputIo(PathBuf, io::Error),
    StdinIo(io::Error),
    TemplateIo(PathBuf, io::Error),
    TemplateExtension {
        path: PathBuf,
        expected: &'static str,
    },
    InvalidTemplate(PathBuf, String),
    MissingImage(PathBuf, io::Error),
    UnsupportedImage(PathBuf),
    RasterImageRequired(&'static str),
    TypstCompile(String),
    OutputIo(PathBuf, io::Error),
    OutputZip(PathBuf, String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputIo(path, error) => {
                write!(formatter, "cannot read input {}: {error}", path.display())
            }
            Self::StdinIo(error) => write!(formatter, "cannot read Markdown from stdin: {error}"),
            Self::TemplateIo(path, error) => {
                write!(
                    formatter,
                    "cannot read template {}: {error}",
                    path.display()
                )
            }
            Self::TemplateExtension { path, expected } => write!(
                formatter,
                "template {} must have a .{expected} extension",
                path.display()
            ),
            Self::InvalidTemplate(path, message) => {
                write!(formatter, "invalid template {}: {message}", path.display())
            }
            Self::MissingImage(path, error) => {
                write!(formatter, "cannot read image {}: {error}", path.display())
            }
            Self::UnsupportedImage(path) => write!(
                formatter,
                "image {} is not a supported PNG, JPEG, or SVG file",
                path.display()
            ),
            Self::RasterImageRequired(format) => write!(
                formatter,
                "{format} requires raster images (PNG or JPEG); rasterize SVG diagrams first"
            ),
            Self::TypstCompile(message) => write!(formatter, "PDF compilation failed: {message}"),
            Self::OutputIo(path, error) => {
                write!(formatter, "cannot write {}: {error}", path.display())
            }
            Self::OutputZip(path, message) => {
                write!(formatter, "cannot package {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ExportError {}

/// Exports presentation Markdown to PDF, Word, or slides.
///
/// # Errors
///
/// When inputs, templates, or referenced images cannot be read or validated, or when rendering
/// or writing the output fails.
pub(crate) fn run(arguments: &ExportArguments) -> Result<ExportSummary, ExportError> {
    if let Some(template) = &arguments.template {
        validate_template(template, arguments.format)?;
    }

    let (source, base_dir) = read_source(arguments.input.as_deref())?;
    let document = markdown::parse(&source);

    let mut images = Vec::new();
    for block in &document.blocks {
        if let Block::Image { path, .. } = block {
            images.push(markdown::load_image(&base_dir, path)?);
        }
    }

    let metadata = Metadata {
        title: arguments.title.as_deref(),
        date: arguments.date.as_deref(),
        lang: arguments.lang.as_deref(),
    };

    let preview_pages = match arguments.format {
        Format::Pdf => pdf::export(
            &document,
            &images,
            &metadata,
            arguments.template.as_deref(),
            &arguments.output,
            arguments.preview_dir.as_deref(),
        )?,
        Format::Docx => {
            docx::export(
                &document,
                &images,
                &metadata,
                arguments.template.as_deref(),
                &arguments.output,
            )?;
            0
        }
        Format::Pptx => {
            pptx::export(
                &document,
                &images,
                &metadata,
                arguments.template.as_deref(),
                &arguments.output,
            )?;
            0
        }
    };

    Ok(ExportSummary {
        output: arguments.output.clone(),
        preview_pages,
    })
}

fn validate_template(path: &Path, format: Format) -> Result<(), ExportError> {
    let expected = format.template_extension();
    let matches = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected));
    if !matches {
        return Err(ExportError::TemplateExtension {
            path: path.to_path_buf(),
            expected,
        });
    }
    fs::metadata(path).map_err(|error| ExportError::TemplateIo(path.to_path_buf(), error))?;
    Ok(())
}

fn read_source(input: Option<&Path>) -> Result<(String, PathBuf), ExportError> {
    match input {
        Some(path) => {
            let text = fs::read_to_string(path)
                .map_err(|error| ExportError::InputIo(path.to_path_buf(), error))?;
            let base = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            Ok((text, base))
        }
        None => {
            let mut text = String::new();
            io::stdin()
                .read_to_string(&mut text)
                .map_err(ExportError::StdinIo)?;
            Ok((text, PathBuf::from(".")))
        }
    }
}
