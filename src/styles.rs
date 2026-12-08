//! Styles: a look defined once and reused by name.
//!
//! A style is a small TOML file holding a template, a palette, fonts and
//! layout defaults. Six are built in. A user's own live in the style
//! directory and are found by file name, so `--style acme` picks up
//! `acme.toml`. Explicit options always beat the style.

use crate::options::{check_colour, check_font, length_to_pt};
use crate::{Options, PageSize, Template};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// (name, TOML source) for the styles compiled into the binary.
pub const BUILT_IN: [(&str, &str); 6] = [
    ("aurora", include_str!("../assets/styles/aurora.toml")),
    ("ember", include_str!("../assets/styles/ember.toml")),
    ("slate", include_str!("../assets/styles/slate.toml")),
    ("plex", include_str!("../assets/styles/plex.toml")),
    ("journal", include_str!("../assets/styles/journal.toml")),
    ("mono", include_str!("../assets/styles/mono.toml")),
];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// One line shown by `typesetter styles list`.
    #[serde(default)]
    pub description: String,
    pub template: Option<String>,
    #[serde(default)]
    pub colors: Colors,
    #[serde(default)]
    pub fonts: Fonts,
    #[serde(default)]
    pub page: Page,
    #[serde(default)]
    pub text: Text,
    #[serde(default)]
    pub layout: Layout,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    pub ink: Option<String>,
    pub accent: Option<String>,
    pub accent2: Option<String>,
    pub paper: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fonts {
    pub body: Option<String>,
    pub heading: Option<String>,
    pub mono: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub size: Option<String>,
    pub landscape: Option<bool>,
    pub margin: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub size: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub toc: Option<bool>,
    pub numbered: Option<bool>,
    pub cover: Option<bool>,
    pub header: Option<String>,
    pub footer: Option<String>,
}

/// Where the user's own styles live: `TYPESETTER_STYLE_DIR`, else
/// `$XDG_CONFIG_HOME/typesetter/styles`, else `~/.config/typesetter/styles`.
pub fn user_dir() -> Option<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(dir) = var("TYPESETTER_STYLE_DIR") {
        return Some(dir);
    }
    let config = var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))?;
    Some(config.join("typesetter/styles"))
}

/// A style name is a file stem, never a path.
fn check_name(name: &str) -> Result<()> {
    let ok = !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !ok {
        bail!("style name {name:?} may only use letters, digits, - and _");
    }
    Ok(())
}

/// The TOML source of a named style. A user style shadows a built-in one of the same name.
pub fn source(name: &str) -> Result<String> {
    check_name(name)?;
    if let Some(path) = user_dir().map(|d| d.join(format!("{name}.toml")))
        && path.is_file()
    {
        return std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()));
    }
    if let Some((_, toml)) = BUILT_IN.iter().find(|(n, _)| *n == name) {
        return Ok(toml.to_string());
    }
    let names: Vec<_> = list().into_iter().map(|(n, ..)| n).collect();
    bail!("no style named {name:?}. Available: {}", names.join(", "))
}

pub fn load(name: &str) -> Result<Style> {
    parse(&source(name)?).with_context(|| format!("style {name:?}"))
}

pub fn load_file(path: &Path) -> Result<Style> {
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    parse(&text).with_context(|| format!("style file {}", path.display()))
}

pub fn parse(text: &str) -> Result<Style> {
    let style: Style = toml::from_str(text)?;
    style.validate()?;
    Ok(style)
}

/// Every style that can be named: (name, description, where it comes from).
pub fn list() -> Vec<(String, String, &'static str)> {
    let mut out: Vec<(String, String, &'static str)> = Vec::new();
    if let Some(dir) = user_dir()
        && let Ok(entries) = std::fs::read_dir(&dir)
    {
        for path in entries.flatten().map(|e| e.path()) {
            if path.extension().is_some_and(|e| e == "toml")
                && let Some(name) = path.file_stem().and_then(|s| s.to_str())
                && check_name(name).is_ok()
            {
                let description = match load_file(&path) {
                    Ok(style) => style.description,
                    Err(err) => format!("invalid: {err:#}"),
                };
                out.push((name.to_string(), description, "user"));
            }
        }
    }
    out.sort();
    for (name, toml) in BUILT_IN {
        if !out.iter().any(|(n, ..)| n == name) {
            let description = parse(toml).map(|s| s.description).unwrap_or_default();
            out.push((name.to_string(), description, "built in"));
        }
    }
    out
}

impl Style {
    fn validate(&self) -> Result<()> {
        if let Some(t) = &self.template {
            Template::parse(t)?;
        }
        let c = &self.colors;
        for (name, value) in [("ink", &c.ink), ("accent", &c.accent), ("accent2", &c.accent2), ("paper", &c.paper)] {
            if let Some(value) = value {
                check_colour(name, value)?;
            }
        }
        let f = &self.fonts;
        for (name, value) in [("body font", &f.body), ("heading font", &f.heading), ("mono font", &f.mono)] {
            if let Some(value) = value {
                check_font(name, value)?;
            }
        }
        if let Some(size) = &self.page.size {
            page_size(size)?;
        }
        if let Some(margin) = &self.page.margin {
            length_to_pt(margin)?;
        }
        Ok(())
    }

    /// Fill every option the caller left unset from this style.
    pub(crate) fn apply(self, opts: &mut Options) -> Result<()> {
        fn fill<T>(slot: &mut Option<T>, value: Option<T>) {
            if slot.is_none() {
                *slot = value;
            }
        }
        if opts.template.is_none()
            && let Some(t) = &self.template
        {
            opts.template = Some(Template::parse(t)?);
        }
        if opts.page.is_none()
            && let Some(size) = &self.page.size
        {
            opts.page = Some(page_size(size)?);
        }
        fill(&mut opts.landscape, self.page.landscape);
        fill(&mut opts.margin, self.page.margin);
        fill(&mut opts.ink, self.colors.ink);
        fill(&mut opts.accent, self.colors.accent);
        fill(&mut opts.accent2, self.colors.accent2);
        fill(&mut opts.paper, self.colors.paper);
        fill(&mut opts.font, self.fonts.body);
        fill(&mut opts.heading_font, self.fonts.heading);
        fill(&mut opts.mono_font, self.fonts.mono);
        fill(&mut opts.font_size, self.text.size);
        fill(&mut opts.toc, self.layout.toc);
        fill(&mut opts.numbered, self.layout.numbered);
        fill(&mut opts.cover, self.layout.cover);
        fill(&mut opts.header, self.layout.header);
        fill(&mut opts.footer, self.layout.footer);
        Ok(())
    }
}

fn page_size(name: &str) -> Result<PageSize> {
    match name {
        "a4" => Ok(PageSize::A4),
        "letter" => Ok(PageSize::Letter),
        other => bail!("unknown page size {other:?} (a4, letter)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_styles_are_valid() {
        for (name, toml) in BUILT_IN {
            let style = parse(toml).unwrap_or_else(|e| panic!("{name}: {e:#}"));
            assert!(!style.description.is_empty(), "{name} has no description");
        }
    }

    #[test]
    fn explicit_options_beat_the_style() {
        let style = parse("template = \"modern\"\n[colors]\naccent = \"#111111\"\n[layout]\ntoc = true\n").unwrap();
        let mut opts = Options { accent: Some("#222222".into()), ..Options::default() };
        style.apply(&mut opts).unwrap();
        assert_eq!(opts.accent.as_deref(), Some("#222222"));
        assert_eq!(opts.template, Some(Template::Modern));
        assert_eq!(opts.toc, Some(true));
    }

    #[test]
    fn rejects_bad_styles() {
        assert!(parse("[colors]\naccent = \"blue\"\n").is_err());
        assert!(parse("template = \"fancy\"\n").is_err());
        assert!(parse("surprise = 1\n").is_err());
        assert!(source("../etc/passwd").is_err());
    }
}
