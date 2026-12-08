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
    /// List or print styles: looks defined once and reused by name.
    Styles {
        #[command(subcommand)]
        action: StylesCmd,
    },
    /// Run as an MCP server on stdin and stdout, offering the `render_pdf` tool.
    Mcp,
    /// Manage the bundled fonts (about 48 MB, downloaded once).
    Fonts {
        #[command(subcommand)]
        action: FontsCmd,
    },
}

#[derive(Subcommand)]
enum StylesCmd {
    /// List every style that can be named, as JSON.
    List,
    /// Print a style's TOML. Redirect it to a file to start a style of your own.
    Show { name: String },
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
    Modern,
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

    /// A named style (see `typesetter styles list`) or the path of a style
    /// .toml file. Sets template, colours, fonts and layout in one go. Any
    /// other flag given here overrides the style.
    #[arg(long)]
    style: Option<String>,
    /// Layout: report (default), plain or modern.
    #[arg(long, value_enum)]
    template: Option<TemplateArg>,
    #[arg(long, value_enum)]
    page: Option<PageArg>,
    #[arg(long)]
    landscape: bool,
    /// Page margin, for example 20mm, 2cm, 1in or 72pt.
    #[arg(long)]
    margin: Option<String>,
    /// Body font family. See `typesetter fonts status` for the bundled ones.
    /// Anything else needs --system-fonts.
    #[arg(long)]
    font: Option<String>,
    /// Heading font family.
    #[arg(long)]
    heading_font: Option<String>,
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
    /// Main colour as #rrggbb: headings, links, rules.
    #[arg(long)]
    accent: Option<String>,
    /// Highlight colour as #rrggbb.
    #[arg(long)]
    accent2: Option<String>,
    /// Text colour as #rrggbb.
    #[arg(long)]
    ink: Option<String>,
    /// Tint behind cards, code and table rows, as #rrggbb.
    #[arg(long)]
    paper: Option<String>,
    /// Add a table of contents.
    #[arg(long)]
    toc: bool,
    /// Number the headings.
    #[arg(long)]
    numbered: bool,
    /// Add a cover page. Needs a title.
    #[arg(long)]
    cover: bool,
    /// Title, overriding front matter.
    #[arg(long)]
    title: Option<String>,
    /// Subtitle, overriding front matter.
    #[arg(long)]
    subtitle: Option<String>,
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
        Cmd::Styles { action } => styles(action),
        Cmd::Fonts { action } => fonts(action),
        Cmd::Mcp => mcp::serve(),
    };
    if let Err(err) = result {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn styles(action: StylesCmd) -> Result<()> {
    use typesetter::styles;
    match action {
        StylesCmd::List => {
            let list: Vec<_> = styles::list()
                .into_iter()
                .map(|(name, description, source)| {
                    serde_json::json!({"name": name, "description": description, "source": source})
                })
                .collect();
            println!(
                "{}",
                serde_json::json!({"styles": list, "user_dir": styles::user_dir()})
            );
        }
        StylesCmd::Show { name } => print!("{}", styles::source(&name)?),
    }
    Ok(())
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

    // Anything that looks like a file is a style file. A bare word is a name.
    let (style, style_file) = match args.style {
        Some(s) if s.ends_with(".toml") || s.contains('/') => (None, Some(PathBuf::from(s))),
        other => (other, None),
    };
    // A switch that is absent leaves the choice to the style.
    let on = |flag: bool| flag.then_some(true);

    let opts = Options {
        style,
        style_file,
        template: args.template.map(|t| match t {
            TemplateArg::Report => Template::Report,
            TemplateArg::Plain => Template::Plain,
            TemplateArg::Modern => Template::Modern,
        }),
        page: args.page.map(|p| match p {
            PageArg::A4 => PageSize::A4,
            PageArg::Letter => PageSize::Letter,
        }),
        landscape: on(args.landscape),
        margin: args.margin,
        font: args.font,
        heading_font: args.heading_font,
        mono_font: args.mono_font,
        font_size: args.font_size,
        accent: args.accent,
        accent2: args.accent2,
        ink: args.ink,
        paper: args.paper,
        toc: on(args.toc),
        numbered: on(args.numbered),
        cover: on(args.cover),
        title: args.title,
        subtitle: args.subtitle,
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
