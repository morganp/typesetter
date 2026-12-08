use anyhow::{Result, bail};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSize {
    A4,
    Letter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    /// Accent colour, running header, centred title block.
    Report,
    /// Black and white, no running header.
    Plain,
    /// Designed layout: display headings, dark table headers, full page cover.
    Modern,
}

impl Template {
    pub fn name(self) -> &'static str {
        match self {
            Self::Report => "report",
            Self::Plain => "plain",
            Self::Modern => "modern",
        }
    }

    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "report" => Ok(Self::Report),
            "plain" => Ok(Self::Plain),
            "modern" => Ok(Self::Modern),
            other => bail!("unknown template {other:?} (report, plain, modern)"),
        }
    }
}

/// Rendering hints. Every field is data: nothing here is evaluated as code.
///
/// A `None` falls through to the style, if one is named, and then to the
/// template's own default. So an explicit option always beats the style.
#[derive(Debug, Clone)]
pub struct Options {
    /// A named style: built in, or a file in the user's style directory.
    /// The markdown's front matter can also name one (`style: aurora`).
    pub style: Option<String>,
    /// A style file given by path. Only for trusted callers: this never comes
    /// from the markdown.
    pub style_file: Option<PathBuf>,
    pub template: Option<Template>,
    pub page: Option<PageSize>,
    pub landscape: Option<bool>,
    /// Length with unit: `20mm`, `2cm`, `1in`, `72pt`.
    pub margin: Option<String>,
    pub font: Option<String>,
    pub heading_font: Option<String>,
    pub mono_font: Option<String>,
    /// Body size in points.
    pub font_size: Option<f64>,
    /// Colours as `#rrggbb`. `accent` is the main colour, `accent2` the
    /// highlight, `ink` the text, `paper` the tint behind cards and tables.
    pub accent: Option<String>,
    pub accent2: Option<String>,
    pub ink: Option<String>,
    pub paper: Option<String>,
    pub toc: Option<bool>,
    pub numbered: Option<bool>,
    /// A cover page. Needs a title.
    pub cover: Option<bool>,
    /// Override front matter.
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
    /// Format strings with `{page} {pages} {title} {author} {date}`, parts
    /// split by `|`. An empty string turns the band off.
    pub header: Option<String>,
    pub footer: Option<String>,
    /// Render fenced `mermaid`, `dot`, `wavedrom`, `fretdrom` and `drumdrom`
    /// blocks as diagrams. When off they stay as code blocks.
    pub diagrams: bool,
    /// Directory holding the bundled fonts. `None` uses `fonts::default_dir()`.
    pub font_dir: Option<PathBuf>,
    /// Also search fonts installed on this machine. Needed for a `font` that
    /// is not in the bundled set. Output then depends on the machine.
    pub system_fonts: bool,
    /// Per subprocess.
    pub timeout: Duration,
    pub max_input_bytes: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            style: None,
            style_file: None,
            template: None,
            page: None,
            landscape: None,
            margin: None,
            font: None,
            heading_font: None,
            mono_font: None,
            font_size: None,
            accent: None,
            accent2: None,
            ink: None,
            paper: None,
            toc: None,
            numbered: None,
            cover: None,
            title: None,
            subtitle: None,
            author: None,
            date: None,
            header: None,
            footer: None,
            diagrams: true,
            font_dir: None,
            system_fonts: false,
            timeout: Duration::from_secs(60),
            max_input_bytes: 5 * 1024 * 1024,
        }
    }
}

/// Fallback families when the bundled fonts are not installed.
#[cfg(target_os = "macos")]
const SYSTEM_FALLBACK: &str =
    "Hiragino Mincho ProN,Apple SD Gothic Neo,Songti SC,Apple Symbols,Apple Color Emoji";
#[cfg(not(target_os = "macos"))]
const SYSTEM_FALLBACK: &str =
    "Noto Serif CJK JP,Noto Sans CJK KR,Noto Sans CJK SC,Noto Sans Symbols 2,Noto Color Emoji";

pub(crate) fn check_colour(name: &str, value: &str) -> Result<()> {
    let hex = value.strip_prefix('#').unwrap_or("");
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("{name} {value:?} must look like #1c6b72");
    }
    Ok(())
}

pub(crate) fn check_font(name: &str, value: &str) -> Result<()> {
    if value.is_empty() || value.len() > 80 || value.contains(',') || value.chars().any(char::is_control) {
        bail!("{name} {value:?} is not a valid font family name");
    }
    Ok(())
}

impl Options {
    pub fn validate(&self) -> Result<()> {
        if let Some(m) = &self.margin {
            let pt = length_to_pt(m)?;
            if !(0.0..=300.0).contains(&pt) {
                bail!("margin {m} is out of range (0 to 300pt)");
            }
        }
        if let Some(s) = self.font_size
            && !(4.0..=40.0).contains(&s)
        {
            bail!("font size {s} is out of range (4 to 40)");
        }
        let colours = [
            ("accent", &self.accent),
            ("accent2", &self.accent2),
            ("ink", &self.ink),
            ("paper", &self.paper),
        ];
        for (name, value) in colours {
            if let Some(value) = value {
                check_colour(name, value)?;
            }
        }
        let fonts = [
            ("font", &self.font),
            ("heading font", &self.heading_font),
            ("mono font", &self.mono_font),
        ];
        for (name, value) in fonts {
            if let Some(value) = value {
                check_font(name, value)?;
            }
        }
        Ok(())
    }

    /// Key/value pairs for `typst compile --input`. Only values that were set
    /// are sent: the theme holds each template's defaults.
    pub(crate) fn typst_inputs(&self, bundled: bool) -> Vec<(&'static str, String)> {
        let fallback = if bundled { crate::fonts::BUNDLED_FALLBACK } else { SYSTEM_FALLBACK };
        let mut v = vec![("fallback-fonts", fallback.to_string())];
        if let Some(t) = self.template {
            v.push(("template", t.name().to_string()));
        }
        if let Some(p) = self.page {
            let paper = match p {
                PageSize::A4 => "a4",
                PageSize::Letter => "us-letter",
            };
            v.push(("page-size", paper.to_string()));
        }
        let flags = [
            ("landscape", self.landscape),
            ("toc", self.toc),
            ("numbered", self.numbered),
            ("cover", self.cover),
        ];
        for (key, value) in flags {
            if let Some(value) = value {
                v.push((key, value.to_string()));
            }
        }
        if let Some(m) = &self.margin {
            // validate() has already accepted it.
            v.push(("margin-pt", length_to_pt(m).unwrap_or(62.0).to_string()));
        }
        if let Some(s) = self.font_size {
            v.push(("font-size-pt", s.to_string()));
        }
        let strings = [
            ("font", &self.font),
            ("heading-font", &self.heading_font),
            ("mono-font", &self.mono_font),
            ("accent", &self.accent),
            ("accent2", &self.accent2),
            ("ink", &self.ink),
            ("paper", &self.paper),
            ("header", &self.header),
            ("footer", &self.footer),
        ];
        for (key, value) in strings {
            if let Some(value) = value {
                v.push((key, value.clone()));
            }
        }
        v
    }
}

/// Parse `20mm`, `2cm`, `1in` or `72pt` into points.
pub(crate) fn length_to_pt(s: &str) -> Result<f64> {
    let s = s.trim();
    let units = [("mm", 72.0 / 25.4), ("cm", 72.0 / 2.54), ("in", 72.0), ("pt", 1.0)];
    for (unit, factor) in units {
        if let Some(num) = s.strip_suffix(unit) {
            let n: f64 = num
                .trim()
                .parse()
                .map_err(|_| anyhow::anyhow!("length {s:?} is not a number followed by mm, cm, in or pt"))?;
            if !n.is_finite() {
                bail!("length {s:?} is not finite");
            }
            return Ok(n * factor);
        }
    }
    bail!("length {s:?} needs a unit: mm, cm, in or pt")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        assert!((length_to_pt("1in").unwrap() - 72.0).abs() < 1e-9);
        assert!((length_to_pt("25.4mm").unwrap() - 72.0).abs() < 1e-9);
        assert!(length_to_pt("20").is_err());
        assert!(length_to_pt("abcmm").is_err());
    }

    #[test]
    fn rejects_bad_values() {
        let bad = |f: fn(&mut Options)| {
            let mut o = Options::default();
            f(&mut o);
            o.validate().is_err()
        };
        assert!(bad(|o| o.accent = Some("red".into())));
        assert!(bad(|o| o.paper = Some("#12".into())));
        assert!(bad(|o| o.margin = Some("900mm".into())));
        assert!(bad(|o| o.font_size = Some(400.0)));
        assert!(bad(|o| o.font = Some("A,B".into())));
        assert!(bad(|o| o.heading_font = Some("".into())));
        assert!(Options::default().validate().is_ok());
    }
}
