//! Typesetter core: markdown plus options in, PDF bytes out.
//!
//! Pipeline: pandoc (gfm reader) to a JSON AST, sanitise the AST in Rust
//! (images, diagrams, raw blocks, metadata overrides), pandoc AST to Typst markup,
//! then `typst compile` inside a throwaway job directory.
//!
//! This module knows nothing about the CLI or MCP. Wrappers stay thin.

mod diagrams;
pub mod fonts;
mod options;
mod process;
mod sanitize;
mod svg;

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

    // Bundled fonts make output the same on every machine. Without them the
    // render still works, on whatever fonts this machine has.
    let font_dir = opts.font_dir.clone().or_else(fonts::default_dir);
    let bundled = font_dir.as_deref().filter(|dir| fonts::is_installed(dir));
    if bundled.is_none() {
        warnings.push(
            "bundled fonts are not installed, so system fonts were used and output may differ \
             between machines. Run `typesetter fonts install`"
                .to_string(),
        );
    }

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

    // SVG images and diagrams name fonts that are not in the bundled set.
    if bundled.is_some() && !opts.system_fonts {
        for entry in std::fs::read_dir(root.join("img"))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "svg")
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                std::fs::write(&path, svg::rewrite_fonts(&text))?;
            }
        }
    }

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
    if let Some(dir) = bundled {
        cmd.arg("--font-path").arg(dir);
        if !opts.system_fonts {
            cmd.arg("--ignore-system-fonts");
        }
    }
    for (key, value) in opts.typst_inputs(bundled.is_some()) {
        cmd.arg("--input").arg(format!("{key}={value}"));
    }
    cmd.arg(root.join("main.typ")).arg(root.join("out.pdf"));
    let out = process::run(&mut cmd, b"", opts.timeout).context("typst compile")?;
    for line in String::from_utf8_lossy(&out.stderr).lines() {
        if let Some(pos) = line.find("warning: ") {
            let mut msg = line[pos + "warning: ".len()..].to_string();
            if msg.starts_with("unknown font family") && bundled.is_some() && !opts.system_fonts {
                msg.push_str(
                    " (not in the bundled set: Libertinus Serif, Noto Sans, New Computer Modern, \
                     DejaVu Sans Mono. Pass --system-fonts to use a font installed on this machine)",
                );
            }
            if !warnings.contains(&msg) {
                warnings.push(msg);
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
