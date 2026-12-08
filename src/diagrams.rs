//! Renders fenced diagram blocks to images with external tools.
//!
//! Each tool runs as a subprocess on a source file inside the job directory.
//! Tools are found on PATH, or through an environment variable that names
//! the executable (for example `TYPESETTER_FRETDROM=/path/to/fretdrom/bin/cli.js`).
//!
//! Diagram source is untrusted, like the rest of the markdown. All five tools
//! parse data and do not evaluate code. Mermaid is the exception worth
//! knowing about: `mmdc` drives a headless browser, which is slow (seconds)
//! and a larger attack surface. Its network access is blocked here.

use crate::process;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const MAX_SOURCE_BYTES: usize = 200 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Mermaid,
    Dot,
    Wavedrom,
    Fretdrom,
    Drumdrom,
}

impl Kind {
    /// Match the language of a fenced code block.
    pub(crate) fn from_lang(lang: &str) -> Option<Self> {
        match lang.to_ascii_lowercase().as_str() {
            "mermaid" => Some(Self::Mermaid),
            "dot" | "graphviz" => Some(Self::Dot),
            "wavedrom" => Some(Self::Wavedrom),
            "fretdrom" => Some(Self::Fretdrom),
            "drumdrom" => Some(Self::Drumdrom),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Mermaid => "mermaid",
            Self::Dot => "dot",
            Self::Wavedrom => "wavedrom",
            Self::Fretdrom => "fretdrom",
            Self::Drumdrom => "drumdrom",
        }
    }

    /// (environment variable, default executable name)
    fn tool(self) -> (&'static str, &'static str) {
        match self {
            Self::Mermaid => ("TYPESETTER_MMDC", "mmdc"),
            Self::Dot => ("TYPESETTER_DOT", "dot"),
            Self::Wavedrom => ("TYPESETTER_WAVEDROM", "wavedrom-cli"),
            Self::Fretdrom => ("TYPESETTER_FRETDROM", "fretdrom"),
            Self::Drumdrom => ("TYPESETTER_DRUMDROM", "drumdrom"),
        }
    }

    fn command(self) -> Command {
        let (var, default) = self.tool();
        match std::env::var_os(var) {
            Some(path) if !path.is_empty() => Command::new(path),
            _ => Command::new(default),
        }
    }
}

/// Render one diagram. `work` is a scratch directory for this diagram and
/// `out_stem` the output path without extension. Returns the extension of
/// the file written, or a reason the caller reports as a
/// warning while leaving the source visible as a code block.
pub(crate) fn render(
    kind: Kind,
    source: &str,
    work: &Path,
    out_stem: &Path,
    timeout: Duration,
) -> Result<&'static str, String> {
    if source.len() > MAX_SOURCE_BYTES {
        return Err(format!("source is over {} KB", MAX_SOURCE_BYTES / 1024));
    }
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let input = work.join("source.txt");
    std::fs::write(&input, source).map_err(|e| e.to_string())?;
    let svg = out_stem.with_extension("svg");

    let mut cmd = kind.command();
    cmd.current_dir(work);
    let ext = match kind {
        Kind::Dot => {
            // dot can name image files in node attributes. In SVG output
            // it only writes a reference to them, which the check below refuses.
            cmd.arg("-Tsvg")
                .arg("-o")
                .arg(&svg)
                .arg(&input);
            "svg"
        }
        Kind::Wavedrom => {
            cmd.arg("-i").arg(&input).arg("-s").arg(&svg);
            "svg"
        }
        Kind::Fretdrom => {
            cmd.arg("-i").arg(&input).arg("-o").arg(&svg);
            "svg"
        }
        Kind::Drumdrom => {
            cmd.arg("render").arg("-i").arg(&input).arg("-o").arg(&svg);
            // The staff is the default here. A pattern on a triplet grid
            // cannot be engraved, so that case falls back to the lane chart.
            cmd.args(["--style", "staff"]);
            "svg"
        }
        Kind::Mermaid => {
            // HTML labels off: with them on, Mermaid puts label text in
            // <foreignObject>, which Typst does not draw. The seeds make the
            // SVG identical from run to run.
            let config = work.join("mermaid.json");
            std::fs::write(
                &config,
                r#"{"deterministicIds":true,"deterministicIDSeed":"typesetter","handDrawnSeed":1,"htmlLabels":false,"flowchart":{"htmlLabels":false}}"#,
            )
            .map_err(|e| e.to_string())?;
            let puppeteer = work.join("puppeteer.json");
            std::fs::write(
                &puppeteer,
                r#"{"args":["--host-resolver-rules=MAP * ~NOTFOUND"]}"#,
            )
            .map_err(|e| e.to_string())?;
            let mmd = work.join("source.mmd");
            std::fs::rename(&input, &mmd).map_err(|e| e.to_string())?;
            cmd.arg("-q")
                .arg("-i")
                .arg(&mmd)
                .arg("-o")
                .arg(&svg)
                .arg("-c")
                .arg(&config)
                .arg("-p")
                .arg(&puppeteer);
            "svg"
        }
    };

    let mut result = process::run(&mut cmd, b"", timeout);
    if kind == Kind::Drumdrom && result.is_err() {
        let mut lanes = kind.command();
        lanes
            .current_dir(work)
            .arg("render")
            .arg("-i")
            .arg(&input)
            .arg("-o")
            .arg(&svg);
        result = process::run(&mut lanes, b"", timeout);
    }
    result.map_err(|e| first_line(&format!("{e:#}")))?;

    let out = out_stem.with_extension(ext);
    let bytes = std::fs::read(&out).map_err(|_| "the tool wrote no output".to_string())?;
    if bytes.is_empty() {
        return Err("the tool wrote an empty file".into());
    }
    if ext == "svg" {
        // An SVG that pulls in other files or scripts is refused. Typst would
        // only look inside the job directory anyway, and would then fail the
        // whole document rather than this one diagram.
        let text = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        if text.contains("<image") || text.contains("<script") || text.contains("<foreignobject") {
            let _ = std::fs::remove_file(&out);
            return Err("output embeds an external image, script or HTML".into());
        }
    }
    Ok(ext)
}

fn first_line(s: &str) -> String {
    let line = s.lines().find(|l| !l.trim().is_empty()).unwrap_or(s).trim();
    let mut short: String = line.chars().take(300).collect();
    if line.chars().count() > 300 {
        short.push_str("...");
    }
    short
}
