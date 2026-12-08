//! MCP server over stdio: one tool, `render_pdf`, on top of the same core as the CLI.
//!
//! This is the local form. Client and server share a filesystem, so markdown
//! can come in as a path and the PDF goes back as a path. A hosted server
//! cannot do either and will need its own wrapper.

use anyhow::{Context, Result, bail};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig,
};
use rmcp::{ErrorData, ServerHandler, ServiceExt, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use typesetter::{Options, PageSize, Template};

const INSTRUCTIONS: &str = "\
typesetter renders markdown to a typeset PDF. Call render_pdf with a markdown file path \
(or inline markdown) and read the result: `path` is the PDF, and a non-empty `warnings` list \
means part of the document did not render as written (a refused image, a broken diagram, an \
unknown font). Fix the markdown and render again, or tell the user what was left out.";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
enum TemplateArg {
    /// Accent colour, title block, running header.
    Report,
    /// Black and white, no running header.
    Plain,
    /// Designed layout: display headings, dark table headers, full page cover.
    Modern,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
enum PageArg {
    A4,
    Letter,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RenderArgs {
    /// Absolute path of the markdown file to render. Give this or `markdown`, not both.
    markdown_path: Option<String>,
    /// Markdown text to render. Give this or `markdown_path`, not both.
    markdown: Option<String>,
    /// Absolute path for the PDF. Default: beside `markdown_path` with a .pdf
    /// extension, or in the typesetter output directory for inline markdown.
    output_path: Option<String>,
    /// Absolute path of the only directory images may load from. Default: the
    /// directory of `markdown_path`. With inline markdown and no directory,
    /// images are not loaded.
    resource_dir: Option<String>,
    /// A named style that sets template, colours, fonts and layout in one go:
    /// aurora, ember, slate, plex (designed, modern layout), journal (classic
    /// serif) or mono (black and white), or one of the user's own. This is the
    /// simplest way to get a good looking document. Other arguments override it.
    style: Option<String>,
    /// Layout: report (default), plain or modern.
    template: Option<TemplateArg>,
    /// Paper size. Default: a4.
    page: Option<PageArg>,
    /// Landscape pages. Useful for wide tables.
    landscape: Option<bool>,
    /// Page margin with a unit, for example 20mm, 2cm, 1in or 72pt.
    margin: Option<String>,
    /// Body font. Bundled: Libertinus Serif, Source Serif 4, Inter, IBM Plex
    /// Sans, Noto Sans, New Computer Modern. Any other family also needs
    /// `system_fonts`.
    font: Option<String>,
    /// Heading font. Bundled display choices: Fraunces, DM Serif Display, Space Grotesk.
    heading_font: Option<String>,
    /// Code font. Default: DejaVu Sans Mono.
    mono_font: Option<String>,
    /// Body font size in points. Default: 10.5.
    font_size: Option<f64>,
    /// Main colour as #rrggbb: headings, links, rules.
    accent: Option<String>,
    /// Highlight colour as #rrggbb.
    accent2: Option<String>,
    /// Add a cover page. Needs a title.
    cover: Option<bool>,
    /// Subtitle, overriding the YAML front matter.
    subtitle: Option<String>,
    /// Add a table of contents.
    toc: Option<bool>,
    /// Number the headings.
    numbered: Option<bool>,
    /// Title, overriding the YAML front matter.
    title: Option<String>,
    /// Author, overriding the YAML front matter.
    author: Option<String>,
    /// Date text, overriding the YAML front matter.
    date: Option<String>,
    /// Running header. Placeholders {page} {pages} {title} {author} {date};
    /// split left, centre and right parts with |; empty string for none.
    header: Option<String>,
    /// Running footer, same format as `header`. Default: Page {page} of {pages}.
    footer: Option<String>,
    /// Set false to leave mermaid, dot, wavedrom, fretdrom and drumdrom blocks as code.
    diagrams: Option<bool>,
    /// Also use fonts installed on this machine. Output then depends on the machine.
    system_fonts: Option<bool>,
}

#[derive(Clone)]
struct Server;

#[tool_router]
impl Server {
    /// Render markdown to a PDF file and return where it was written.
    ///
    /// The markdown is GitHub flavoured, plus YAML front matter (title, author,
    /// date), footnotes, definition lists, task lists and LaTeX math in
    /// $inline$ and $$display$$ form. Fenced code blocks tagged mermaid, dot,
    /// graphviz, wavedrom, fretdrom or drumdrom are drawn as diagrams. Raw
    /// HTML is not rendered. Blocks fenced with `:::` add layout: `::: lead`,
    /// `::: cards` (a list of **figure** label items), `::: columns` holding
    /// `::: column` blocks, `::: {.callout title="..."}`, `::: pullquote` and
    /// `::: pagebreak`. GitHub alerts (`> [!NOTE]`) work too. Images load only from the resource directory,
    /// by relative path; URLs and paths outside it are refused.
    ///
    /// Returns JSON: `path` (absolute PDF path), `pages`, `bytes` and
    /// `warnings`. Each warning names something that was left out or changed.
    #[tool(name = "render_pdf")]
    async fn render_pdf(&self, args: Parameters<RenderArgs>) -> Result<CallToolResult, ErrorData> {
        // Rendering runs subprocesses and blocks, so it goes to the blocking pool.
        let outcome = tokio::task::spawn_blocking(move || render(args.0))
            .await
            .unwrap_or_else(|e| Err(anyhow::anyhow!("render task failed: {e}")));
        Ok(match outcome {
            Ok(value) => {
                let mut result = CallToolResult::success(vec![ContentBlock::text(value.to_string())]);
                result.structured_content = Some(value);
                result
            }
            // A failed render is a tool result the model can read and act on,
            // not a protocol error.
            Err(err) => CallToolResult::error(vec![ContentBlock::text(format!("{err:#}"))]),
        })
    }
}

#[tool_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("typesetter", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

fn absolute(name: &str, value: &str) -> Result<PathBuf> {
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        bail!("{name} must be an absolute path, got {value:?}");
    }
    Ok(path)
}

/// Where PDFs from inline markdown go when no output path is given.
fn output_dir() -> Result<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    var("TYPESETTER_OUTPUT_DIR")
        .or_else(|| var("HOME").map(|h| h.join("Documents/typesetter")))
        .context("no home directory; set TYPESETTER_OUTPUT_DIR or pass output_path")
}

/// A file name for inline markdown: its title or first heading, plus a short
/// hash of the content so different documents do not overwrite each other.
fn default_name(markdown: &str, title: Option<&str>) -> String {
    let heading = markdown.lines().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("title:")
            .or_else(|| line.strip_prefix("# "))
            .map(|s| s.trim().trim_matches(['"', '\'']).to_string())
    });
    let source = title.map(str::to_string).or(heading).unwrap_or_default();
    let mut slug = String::new();
    for ch in source.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug: String = slug.trim_end_matches('-').chars().take(48).collect();
    let slug = if slug.is_empty() { "document".to_string() } else { slug };
    let hash: String = Sha256::digest(markdown.as_bytes())
        .iter()
        .take(4)
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{slug}-{hash}.pdf")
}

fn render(args: RenderArgs) -> Result<serde_json::Value> {
    let input = args.markdown_path.as_deref().map(|p| absolute("markdown_path", p)).transpose()?;
    let markdown = match (&input, args.markdown) {
        (Some(_), Some(_)) => bail!("give markdown_path or markdown, not both"),
        (None, None) => bail!("give markdown_path or markdown"),
        (Some(path), None) => std::fs::read_to_string(path)
            .with_context(|| format!("reading {}", path.display()))?,
        (None, Some(text)) => text,
    };

    let resource_dir = match (&args.resource_dir, &input) {
        (Some(dir), _) => Some(absolute("resource_dir", dir)?),
        (None, Some(path)) => path.parent().map(Path::to_path_buf),
        (None, None) => None,
    };
    let output = match (&args.output_path, &input) {
        (Some(path), _) => absolute("output_path", path)?,
        (None, Some(path)) => path.with_extension("pdf"),
        (None, None) => output_dir()?.join(default_name(&markdown, args.title.as_deref())),
    };

    let defaults = Options::default();
    let opts = Options {
        style: args.style,
        template: args.template.map(|t| match t {
            TemplateArg::Report => Template::Report,
            TemplateArg::Plain => Template::Plain,
            TemplateArg::Modern => Template::Modern,
        }),
        page: args.page.map(|p| match p {
            PageArg::A4 => PageSize::A4,
            PageArg::Letter => PageSize::Letter,
        }),
        landscape: args.landscape,
        margin: args.margin,
        font: args.font,
        heading_font: args.heading_font,
        mono_font: args.mono_font,
        font_size: args.font_size,
        accent: args.accent,
        accent2: args.accent2,
        toc: args.toc,
        numbered: args.numbered,
        cover: args.cover,
        title: args.title,
        subtitle: args.subtitle,
        author: args.author,
        date: args.date,
        header: args.header,
        footer: args.footer,
        diagrams: args.diagrams.unwrap_or(true),
        system_fonts: args.system_fonts.unwrap_or(false),
        ..defaults
    };

    let rendered = typesetter::render(&markdown, resource_dir.as_deref(), &opts)?;
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(&output, &rendered.pdf).with_context(|| format!("writing {}", output.display()))?;
    let path = output.canonicalize().unwrap_or(output);
    Ok(serde_json::json!({
        "path": path,
        "pages": rendered.pages,
        "bytes": rendered.pdf.len(),
        "warnings": rendered.warnings,
    }))
}

/// Serve MCP on stdin and stdout until the client disconnects.
pub fn serve() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("starting async runtime")?;
    runtime.block_on(async {
        let service = Server
            .serve(rmcp::transport::stdio())
            .await
            .context("starting MCP server")?;
        service.waiting().await.context("MCP server stopped")?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::default_name;

    #[test]
    fn names() {
        let a = default_name("# Weekly Sync: 8 Dec\n\ntext", None);
        assert!(a.starts_with("weekly-sync-8-dec-") && a.ends_with(".pdf"), "{a}");
        assert!(default_name("---\ntitle: \"Q4 Report\"\n---\n", None).starts_with("q4-report-"));
        assert!(default_name("no heading", None).starts_with("document-"));
        assert!(default_name("# A", Some("Given")).starts_with("given-"));
        assert_ne!(default_name("# A\n1", None), default_name("# A\n2", None));
    }
}
