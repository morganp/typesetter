//! Typesetter core: markdown plus options in, PDF bytes out.
//!
//! Pipeline: pandoc (gfm reader) to a JSON AST, sanitise the AST in Rust
//! (images, diagrams, raw blocks, metadata overrides), pandoc AST to Typst markup,
//! then `typst compile` inside a throwaway job directory.
//!
//! This module knows nothing about the CLI or MCP. Wrappers stay thin.

mod diagrams;
mod options;
mod process;
mod sanitize;

pub use options::{Options, PageSize, Template};

use anyhow::{Context, Result, bail};
use std::path::Path;
use std::process::Command;

const THEME: &str = include_str!("../assets/theme.typ");
const TEMPLATE: &str = include_str!("../assets/template.typ");

/// Pandoc reader. `gfm` rather than `markdown`: no raw TeX, no raw attribute
/// blocks, no citation syntax, so `C:\path` and `@name` survive and callers
/// cannot pass Typst code through.
const READER: &str = "gfm+tex_math_dollars+definition_lists+yaml_metadata_block+smart";

/// A finished render.
#[derive(Debug)]
pub struct Rendered {
    pub pdf: Vec<u8>,
    pub pages: usize,
    /// Non-fatal problems: images that were refused or missing, Typst warnings.
    pub warnings: Vec<String>,
}

/// Render markdown to PDF.
///
/// `resource_dir` is the only directory images may be loaded from. With
/// `None`, every image is replaced by a placeholder.
pub fn render(markdown: &str, resource_dir: Option<&Path>, opts: &Options) -> Result<Rendered> {
    opts.validate()?;
    if markdown.len() > opts.max_input_bytes {
        bail!(
            "input is {} bytes, over the {} byte limit",
            markdown.len(),
            opts.max_input_bytes
        );
    }

    let job = tempfile::Builder::new()
        .prefix("typesetter-")
        .tempdir()
        .context("creating job directory")?;
    let root = job.path();
    let mut warnings = Vec::new();

    // 1. Markdown to pandoc JSON AST. Pandoc reads stdin only.
    let ast = process::run(
        Command::new("pandoc").args(["--sandbox", "-f", READER, "-t", "json"]),
        markdown.as_bytes(),
        opts.timeout,
    )
    .context("pandoc (markdown to AST)")?;
    let mut ast: serde_json::Value =
        serde_json::from_slice(&ast.stdout).context("parsing pandoc AST")?;

    // 2. Sanitise: copy allowed images into the job root, drop raw nodes,
    //    apply title/author/date overrides.
    sanitize::apply(&mut ast, resource_dir, root, opts, &mut warnings)?;

    // 3. AST to Typst markup with our template.
    std::fs::write(root.join("theme.typ"), THEME)?;
    let template_path = root.join("template.typ");
    std::fs::write(&template_path, TEMPLATE)?;
    let typ = process::run(
        Command::new("pandoc")
            .args(["--sandbox", "-f", "json", "-t", "typst", "--columns=10000"])
            .arg("--template")
            .arg(&template_path),
        &serde_json::to_vec(&ast)?,
        opts.timeout,
    )
    .context("pandoc (AST to Typst)")?;
    std::fs::write(root.join("main.typ"), &typ.stdout)?;

    // 4. Compile. `--root` confines every file read to the job directory.
    //    The package dirs point at an empty folder inside it.
    let packages = root.join("packages");
    std::fs::create_dir(&packages)?;
    let mut cmd = Command::new("typst");
    cmd.arg("compile")
        .arg("--root")
        .arg(root)
        .arg("--package-path")
        .arg(&packages)
        .arg("--package-cache-path")
        .arg(&packages)
        .args(["--diagnostic-format", "short"]);
    for (key, value) in opts.typst_inputs() {
        cmd.arg("--input").arg(format!("{key}={value}"));
    }
    cmd.arg(root.join("main.typ")).arg(root.join("out.pdf"));
    let out = process::run(&mut cmd, b"", opts.timeout).context("typst compile")?;
    for line in String::from_utf8_lossy(&out.stderr).lines() {
        if let Some(pos) = line.find("warning: ") {
            let msg = &line[pos + "warning: ".len()..];
            if !warnings.iter().any(|w| w == msg) {
                warnings.push(msg.to_string());
            }
        }
    }

    let pdf = std::fs::read(root.join("out.pdf")).context("reading compiled PDF")?;
    let pages = lopdf::Document::load_mem(&pdf)
        .context("inspecting PDF")?
        .get_pages()
        .len();

    Ok(Rendered {
        pdf,
        pages,
        warnings,
    })
}
