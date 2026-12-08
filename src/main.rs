mod mcp;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;
use typesetter::{Options, PageSize, Template};

#[derive(Parser)]
#[command(version, about = "Render markdown to PDF")]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Render a markdown file to PDF and print a JSON result on stdout.
    Render(Box<RenderArgs>),
    /// Run as an MCP server on stdin and stdout, offering the `render_pdf` tool.
    Mcp,
    /// Manage the bundled fonts (about 42 MB, downloaded once).
    Fonts {
        #[command(subcommand)]
        action: FontsCmd,
    },
}

#[derive(Subcommand)]
enum FontsCmd {
    /// Download missing fonts and verify their checksums.
    Install {
        /// Target directory. Defaults to the standard font directory.
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Show where the fonts are expected and whether they are complete.
    Status,
}

#[derive(Clone, Copy, ValueEnum)]
enum PageArg {
    A4,
    Letter,
}

#[derive(Clone, Copy, ValueEnum)]
enum TemplateArg {
    Report,
    Plain,
}

#[derive(clap::Args)]
struct RenderArgs {
    /// Markdown file, or `-` for stdin.
    input: PathBuf,
    /// Output PDF. Defaults to the input path with a .pdf extension.
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Only directory images may be loaded from. Defaults to the input file's
    /// directory. With stdin and no directory, images are not loaded.
    #[arg(long)]
    resource_dir: Option<PathBuf>,

    #[arg(long, value_enum, default_value = "report")]
    template: TemplateArg,
    #[arg(long, value_enum, default_value = "a4")]
    page: PageArg,
    #[arg(long)]
    landscape: bool,
    /// Page margin, for example 20mm, 2cm, 1in or 72pt.
    #[arg(long)]
    margin: Option<String>,
    /// Body font family. Bundled: Libertinus Serif (default), Noto Sans,
    /// New Computer Modern. Anything else needs --system-fonts.
    #[arg(long)]
    font: Option<String>,
    /// Also use fonts installed on this machine.
    #[arg(long)]
    system_fonts: bool,
    /// Directory holding the bundled fonts.
    #[arg(long)]
    font_dir: Option<PathBuf>,
    /// Code font family.
    #[arg(long)]
    mono_font: Option<String>,
    /// Body font size in points.
    #[arg(long)]
    font_size: Option<f64>,
    /// Accent colour as #rrggbb.
    #[arg(long)]
    accent: Option<String>,
    /// Add a table of contents.
    #[arg(long)]
    toc: bool,
    /// Number the headings.
    #[arg(long)]
    numbered: bool,
    /// Title, overriding front matter.
    #[arg(long)]
    title: Option<String>,
    /// Author, overriding front matter.
    #[arg(long)]
    author: Option<String>,
    /// Date text, overriding front matter.
    #[arg(long)]
    date: Option<String>,
    /// Running header. Placeholders: {page} {pages} {title} {author} {date}.
    /// Split left, centre and right parts with `|`. Empty string for none.
    #[arg(long)]
    header: Option<String>,
    /// Running footer, same format as --header.
    #[arg(long)]
    footer: Option<String>,
    /// Leave mermaid, dot, wavedrom, fretdrom and drumdrom blocks as code.
    #[arg(long)]
    no_diagrams: bool,
    /// Seconds allowed for each pandoc, typst or diagram tool run.
    #[arg(long, default_value_t = 60)]
    timeout: u64,
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Cmd::Render(args) => render(*args),
        Cmd::Fonts { action } => fonts(action),
        Cmd::Mcp => mcp::serve(),
    };
    if let Err(err) = result {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn fonts(action: FontsCmd) -> Result<()> {
    use typesetter::fonts;
    let default = || fonts::default_dir().context("no home directory; set TYPESETTER_FONT_DIR");
    match action {
        FontsCmd::Install { dir } => {
            let dir = match dir {
                Some(dir) => dir,
                None => default()?,
            };
            let fetched = fonts::install(&dir)?;
            println!(
                "{}",
                serde_json::json!({"dir": dir, "downloaded": fetched, "complete": fonts::is_installed(&dir)})
            );
        }
        FontsCmd::Status => {
            let dir = default()?;
            println!(
                "{}",
                serde_json::json!({
                    "dir": dir,
                    "complete": fonts::is_installed(&dir),
                    "missing": fonts::missing(&dir),
                    "families": fonts::BUNDLED_FAMILIES,
                })
            );
        }
    }
    Ok(())
}

fn render(args: RenderArgs) -> Result<()> {
    let from_stdin = args.input.as_os_str() == "-";
    let markdown = if from_stdin {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).context("reading stdin")?;
        s
    } else {
        std::fs::read_to_string(&args.input)
            .with_context(|| format!("reading {}", args.input.display()))?
    };

    let output = match args.output {
        Some(path) => path,
        None if from_stdin => bail!("--output is required when reading from stdin"),
        None => args.input.with_extension("pdf"),
    };
    let resource_dir = match args.resource_dir {
        Some(dir) => Some(dir),
        None if from_stdin => None,
        None => Some(match args.input.parent() {
            Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
            _ => PathBuf::from("."),
        }),
    };

    let opts = Options {
        template: match args.template {
            TemplateArg::Report => Template::Report,
            TemplateArg::Plain => Template::Plain,
        },
        page: match args.page {
            PageArg::A4 => PageSize::A4,
            PageArg::Letter => PageSize::Letter,
        },
        landscape: args.landscape,
        margin: args.margin,
        font: args.font,
        mono_font: args.mono_font,
        font_size: args.font_size,
        accent: args.accent,
        toc: args.toc,
        numbered: args.numbered,
        title: args.title,
        author: args.author,
        date: args.date,
        header: args.header,
        footer: args.footer,
        diagrams: !args.no_diagrams,
        font_dir: args.font_dir,
        system_fonts: args.system_fonts,
        timeout: Duration::from_secs(args.timeout),
        ..Options::default()
    };

    let rendered = typesetter::render(&markdown, resource_dir.as_deref(), &opts)?;

    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    std::fs::write(&output, &rendered.pdf)
        .with_context(|| format!("writing {}", output.display()))?;
    let path = output.canonicalize().unwrap_or(output);

    let result = serde_json::json!({
        "path": path,
        "pages": rendered.pages,
        "bytes": rendered.pdf.len(),
        "warnings": rendered.warnings,
    });
    println!("{result}");
    Ok(())
}
