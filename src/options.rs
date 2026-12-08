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
    /// Accent colour, running header, title block.
    Report,
    /// Black and white, no running header.
    Plain,
}

/// Rendering hints. Every field is data: nothing here is evaluated as code.
#[derive(Debug, Clone)]
pub struct Options {
    pub template: Template,
    pub page: PageSize,
    pub landscape: bool,
    /// Length with unit: `20mm`, `2cm`, `1in`, `72pt`.
    pub margin: Option<String>,
    pub font: Option<String>,
    pub mono_font: Option<String>,
    /// Body size in points.
    pub font_size: Option<f64>,
    /// `#rrggbb`.
    pub accent: Option<String>,
    pub toc: bool,
    pub numbered: bool,
    /// Override front matter.
    pub title: Option<String>,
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
            template: Template::Report,
            page: PageSize::A4,
            landscape: false,
            margin: None,
            font: None,
            mono_font: None,
            font_size: None,
            accent: None,
            toc: false,
            numbered: false,
            title: None,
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
        if let Some(a) = &self.accent {
            let hex = a.strip_prefix('#').unwrap_or("");
            if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                bail!("accent {a:?} must look like #1c6b72");
            }
        }
        for (name, font) in [("font", &self.font), ("mono font", &self.mono_font)] {
            if let Some(f) = font
                && (f.is_empty() || f.len() > 80 || f.contains(',') || f.chars().any(char::is_control))
            {
                bail!("{name} {f:?} is not a valid font family name");
            }
        }
        Ok(())
    }

    /// Key/value pairs for `typst compile --input`.
    pub(crate) fn typst_inputs(&self, bundled: bool) -> Vec<(&'static str, String)> {
        let fallback = if bundled { crate::fonts::BUNDLED_FALLBACK } else { SYSTEM_FALLBACK };
        let mut v = vec![
            (
                "template",
                match self.template {
                    Template::Report => "report",
                    Template::Plain => "plain",
                }
                .to_string(),
            ),
            (
                "paper",
                match self.page {
                    PageSize::A4 => "a4",
                    PageSize::Letter => "us-letter",
                }
                .to_string(),
            ),
            ("landscape", self.landscape.to_string()),
            ("toc", self.toc.to_string()),
            ("numbered", self.numbered.to_string()),
            ("fallback-fonts", fallback.to_string()),
        ];
        if let Some(m) = &self.margin {
            // validate() has already accepted it.
            v.push(("margin-pt", length_to_pt(m).unwrap_or(62.0).to_string()));
        }
        if let Some(s) = self.font_size {
            v.push(("font-size-pt", s.to_string()));
        }
        let strings = [
            ("font", &self.font),
            ("mono-font", &self.mono_font),
            ("accent", &self.accent),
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
fn length_to_pt(s: &str) -> Result<f64> {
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
        assert!(bad(|o| o.margin = Some("900mm".into())));
        assert!(bad(|o| o.font_size = Some(400.0)));
        assert!(bad(|o| o.font = Some("A,B".into())));
        assert!(Options::default().validate().is_ok());
    }
}
