//! Rewrites the pandoc JSON AST before it is turned into Typst.
//!
//! Markdown from other agents is untrusted. This pass is where that is enforced:
//! - images are copied into the job root only if they resolve inside the
//!   resource directory; anything else becomes a visible placeholder;
//! - raw blocks and inlines of every format are removed;
//! - fenced divs (`::: callout`) and GitHub alerts become calls to the theme's
//!   components. Those calls are the only Typst this pass writes itself;
//! - title, author and date overrides replace front matter.

use crate::Options;
use crate::diagrams;
use anyhow::Result;
use serde_json::{Value, json};
use std::path::Path;

const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "svg", "webp"];
const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

pub(crate) fn apply(
    ast: &mut Value,
    resource_dir: Option<&Path>,
    job_root: &Path,
    opts: &Options,
    warnings: &mut Vec<String>,
) -> Result<Option<String>> {
    let resource_dir = match resource_dir {
        Some(dir) => Some(dir.canonicalize()?),
        None => None,
    };
    let img_dir = job_root.join("img");
    std::fs::create_dir_all(&img_dir)?;
    let mut ctx = Ctx {
        resource_dir: resource_dir.as_deref(),
        img_dir: &img_dir,
        count: 0,
        diagrams: 0,
        job_root,
        opts,
        raw_seen: false,
        warnings,
    };
    if let Some(blocks) = ast.get_mut("blocks") {
        walk(blocks, &mut ctx);
    }

    let meta = &mut ast["meta"];
    if !meta.is_object() {
        *meta = json!({});
    }
    // Front matter values can hold inline markup, so they get the same pass.
    walk(meta, &mut ctx);
    let overrides = [
        ("title", &opts.title),
        ("subtitle", &opts.subtitle),
        ("author", &opts.author),
        ("date", &opts.date),
    ];
    for (key, value) in overrides {
        if let Some(value) = value {
            meta[key] = json!({"t": "MetaString", "c": value});
        }
    }

    // `cover-image` goes through the same checks as any other image.
    let mut cover_image = None;
    if let Some(target) = meta_text(&ast["meta"], "cover-image") {
        match copy_image(&target, &mut ctx) {
            Ok(relative) => cover_image = Some(relative),
            Err(reason) => ctx.warnings.push(format!("cover image {target:?} skipped: {reason}")),
        }
    }
    Ok(cover_image)
}

/// A front matter value as plain text.
fn meta_text(meta: &Value, key: &str) -> Option<String> {
    let value = meta.get(key)?;
    let text = match value.get("c") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => plain_text(other),
        None => return None,
    };
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// What the front matter asks for: a style name and whether to add a cover.
pub(crate) fn front_matter(ast: &Value) -> (Option<String>, Option<bool>) {
    let meta = &ast["meta"];
    let cover = match meta.get("cover").and_then(|v| v.get("c")) {
        Some(Value::Bool(b)) => Some(*b),
        _ => None,
    };
    (meta_text(meta, "style"), cover)
}

struct Ctx<'a> {
    resource_dir: Option<&'a Path>,
    img_dir: &'a Path,
    count: usize,
    diagrams: usize,
    job_root: &'a Path,
    opts: &'a Options,
    raw_seen: bool,
    warnings: &'a mut Vec<String>,
}

fn walk(node: &mut Value, ctx: &mut Ctx) {
    match node {
        Value::Array(items) => {
            for item in items {
                walk(item, ctx);
            }
        }
        Value::Object(map) => {
            match map.get("t").and_then(Value::as_str) {
                Some("Image") => {
                    if let Some(replacement) = handle_image(map.get_mut("c"), ctx) {
                        *node = replacement;
                    }
                    return;
                }
                Some("CodeBlock") => {
                    if let Some(figure) = handle_diagram(map.get("c"), ctx) {
                        *node = figure;
                    }
                    return;
                }
                Some("Div") => {
                    // Children first, so anything raw inside is already gone
                    // before this pass adds its own component calls.
                    if let Some(content) = map.get_mut("c") {
                        walk(content, ctx);
                    }
                    if let Some(component) = component(map.get("c")) {
                        *node = component;
                    }
                    return;
                }
                Some("BulletList") => {
                    if let Some(content) = map.get_mut("c") {
                        walk(content, ctx);
                    }
                    // A task list already shows a box per item. Drop the bullet beside it.
                    let is_task = |item: &Value| {
                        matches!(item[0]["c"][0]["c"].as_str(), Some("\u{2610}" | "\u{2612}"))
                    };
                    if map.get("c").and_then(Value::as_array).is_some_and(|items| !items.is_empty() && items.iter().all(is_task)) {
                        let list = Value::Object(map.clone());
                        *node = json!({"t": "Div", "c": [["", [], []], [
                            typst_block("#[\n#set list(marker: [], body-indent: 0pt)".into()),
                            list,
                            typst_block("]".into()),
                        ]]});
                    }
                    return;
                }
                Some("RawBlock") => {
                    // Raw HTML keeps its text and loses its markup. Raw
                    // content in any other format is dropped whole.
                    let text = raw_html_text(map.get("c"));
                    if !ctx.raw_seen {
                        ctx.raw_seen = true;
                        ctx.warnings
                            .push("raw HTML is not rendered: its text is kept, its markup is dropped".into());
                    }
                    *node = if text.is_empty() {
                        json!({"t": "Plain", "c": []})
                    } else {
                        json!({"t": "Para", "c": [{"t": "Str", "c": text}]})
                    };
                    return;
                }
                Some("RawInline") => {
                    let raw = map.get("c").and_then(|c| c[1].as_str()).unwrap_or("");
                    let tag: String = raw.to_ascii_lowercase().split_whitespace().collect();
                    *node = if matches!(tag.as_str(), "<br>" | "<br/>") {
                        json!({"t": "LineBreak"})
                    } else {
                        json!({"t": "Str", "c": ""})
                    };
                    return;
                }
                _ => {}
            }
            for value in map.values_mut() {
                walk(value, ctx);
            }
        }
        _ => {}
    }
}

/// Image content is `[attr, alt inlines, [target, title]]`. On success the
/// target is rewritten to the copy inside the job root and `None` is returned.
/// Otherwise returns a placeholder inline to put in the image's place.
fn handle_image(content: Option<&mut Value>, ctx: &mut Ctx) -> Option<Value> {
    let content = content?;
    let alt = plain_text(&content[1]);
    let target = content[2][0].as_str().unwrap_or("").to_string();
    match copy_image(&target, ctx) {
        Ok(relative) => {
            content[2][0] = Value::String(relative);
            None
        }
        Err(reason) => {
            ctx.warnings.push(format!("image {target:?} skipped: {reason}"));
            let label = if alt.is_empty() {
                "[image not available]".to_string()
            } else {
                format!("[image not available: {alt}]")
            };
            Some(json!({"t": "Emph", "c": [{"t": "Str", "c": label}]}))
        }
    }
}

fn typst_block(code: String) -> Value {
    json!({"t": "RawBlock", "c": ["typst", code]})
}

/// A Typst string literal. The text ends up inside `"..."` in generated
/// markup, so quotes and backslashes must not be able to end it early.
fn typst_string(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

const CALLOUT_KINDS: [&str; 5] = ["note", "tip", "important", "warning", "caution"];

/// Div content is `[[id, classes, attrs], blocks]`. A div whose class names a
/// component becomes a call to the matching function in the theme, wrapped
/// around the div's own (already sanitised) blocks.
fn component(content: Option<&Value>) -> Option<Value> {
    let content = content?;
    let classes: Vec<&str> = content[0][1].as_array()?.iter().filter_map(Value::as_str).collect();
    let attr = |key: &str| {
        content[0][2].as_array()?.iter().find_map(|pair| {
            (pair[0].as_str() == Some(key)).then(|| pair[1].as_str().map(str::to_string))?
        })
    };
    let blocks = content[1].as_array()?.clone();
    let has = |class: &str| classes.contains(&class);
    let wrap = |open: String, inner: Vec<Value>, close: &str| {
        let mut out = vec![typst_block(open)];
        out.extend(inner);
        out.push(typst_block(close.to_string()));
        Some(json!({"t": "Div", "c": [["", [], []], out]}))
    };

    let kind = CALLOUT_KINDS.iter().copied().find(|k| has(k));
    if kind.is_some() || has("callout") {
        let kind = kind
            .map(str::to_string)
            .or_else(|| attr("kind").filter(|k| CALLOUT_KINDS.contains(&k.as_str())))
            .unwrap_or_else(|| "note".to_string());
        // GitHub alerts carry their heading as a nested `title` div. The theme writes its own.
        let body: Vec<Value> = blocks
            .into_iter()
            .filter(|b| !(b["t"] == "Div" && b["c"][0][1].as_array().is_some_and(|c| c.iter().any(|x| x == "title"))))
            .collect();
        let title = attr("title").map_or("none".to_string(), |t| typst_string(&t));
        return wrap(format!("#ts-callout(kind: {}, title: {title})[", typst_string(&kind)), body, "]");
    }
    if has("lead") {
        return wrap("#ts-lead[".into(), blocks, "]");
    }
    if has("pullquote") {
        let by = attr("by").map_or("none".to_string(), |t| typst_string(&t));
        return wrap(format!("#ts-pullquote(by: {by})["), blocks, "]");
    }
    if has("pagebreak") {
        return Some(typst_block("#pagebreak(weak: true)".into()));
    }
    if has("columns") || has("cards") {
        // Columns: one cell per nested `column` div. Cards: one per list item.
        let cells: Vec<Vec<Value>> = if has("cards") {
            blocks
                .iter()
                .filter(|b| b["t"] == "BulletList" || b["t"] == "OrderedList")
                .flat_map(|list| {
                    let items = if list["t"] == "BulletList" { &list["c"] } else { &list["c"][1] };
                    items.as_array().cloned().unwrap_or_default()
                })
                .filter_map(|item| item.as_array().cloned())
                .collect()
        } else {
            blocks.into_iter().map(|b| vec![b]).collect()
        };
        if cells.is_empty() {
            return None;
        }
        let name = if has("cards") { "ts-cards" } else { "ts-columns" };
        let mut out = vec![typst_block(format!("#{name}("))];
        for cell in cells {
            out.push(typst_block("[".into()));
            out.extend(cell);
            out.push(typst_block("],".into()));
        }
        out.push(typst_block(")".into()));
        return Some(json!({"t": "Div", "c": [["", [], []], out]}));
    }
    None
}

/// Code block content is `[[id, classes, attrs], text]`. If the first class
/// names a diagram language, render it and return a figure holding the image.
/// On any failure the code block is left as it is and a warning explains why.
fn handle_diagram(content: Option<&Value>, ctx: &mut Ctx) -> Option<Value> {
    if !ctx.opts.diagrams {
        return None;
    }
    let content = content?;
    let kind = diagrams::Kind::from_lang(content[0][1][0].as_str()?)?;
    let source = content[1].as_str()?;
    ctx.diagrams += 1;
    let n = ctx.diagrams;
    let work = ctx.job_root.join("diagrams").join(n.to_string());
    let stem = ctx.img_dir.join(format!("d{n}"));
    match diagrams::render(kind, source, &work, &stem, ctx.opts.timeout) {
        Ok(ext) => {
            let image = json!({"t": "Image", "c": [
                ["", [], []],
                [{"t": "Str", "c": format!("{} diagram", kind.name())}],
                [format!("img/d{n}.{ext}"), ""]
            ]});
            Some(json!({"t": "Figure", "c": [
                ["", [], []],
                [null, []],
                [{"t": "Plain", "c": [image]}]
            ]}))
        }
        Err(reason) => {
            // Tool errors quote the temporary source path. It means nothing to the caller.
            let reason = reason
                .replace(&format!("{}/", work.display()), "")
                .replace("source.txt: ", "")
                .replace("source.mmd: ", "");
            ctx.warnings.push(format!(
                "{} diagram {n} left as a code block: {reason}",
                kind.name()
            ));
            None
        }
    }
}

fn copy_image(target: &str, ctx: &mut Ctx) -> Result<String, String> {
    if target.contains("://") || target.starts_with("data:") || target.starts_with("//") {
        return Err("remote and data URLs are not loaded".into());
    }
    let dir = ctx
        .resource_dir
        .ok_or("no resource directory was given, so no images are loaded")?;
    // Pandoc percent-encodes spaces in targets.
    let decoded = target.replace("%20", " ");
    // canonicalize resolves `..` and symlinks, so the prefix check below is
    // against the real location of the file.
    let real = dir
        .join(&decoded)
        .canonicalize()
        .map_err(|_| "file not found".to_string())?;
    if !real.starts_with(dir) {
        return Err("path is outside the resource directory".into());
    }
    let ext = real
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .filter(|e| IMAGE_EXTENSIONS.contains(&e.as_str()))
        .ok_or("not a supported image type (png, jpg, gif, svg, webp)")?;
    let meta = std::fs::metadata(&real).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a regular file".into());
    }
    if meta.len() > MAX_IMAGE_BYTES {
        return Err(format!("larger than {} MB", MAX_IMAGE_BYTES / 1024 / 1024));
    }
    ctx.count += 1;
    let name = format!("{}.{ext}", ctx.count);
    std::fs::copy(&real, ctx.img_dir.join(&name)).map_err(|e| e.to_string())?;
    Ok(format!("img/{name}"))
}

/// Text of a raw HTML block with tags removed. Empty for other formats.
fn raw_html_text(content: Option<&Value>) -> String {
    let Some(content) = content else { return String::new() };
    if content[0].as_str() != Some("html") {
        return String::new();
    }
    let mut out = String::new();
    let mut in_tag = false;
    for ch in content[1].as_str().unwrap_or("").chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Flatten inlines to text, for alt text in placeholders.
fn plain_text(node: &Value) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn collect_text(node: &Value, out: &mut String) {
    match node {
        Value::Array(items) => items.iter().for_each(|i| collect_text(i, out)),
        Value::Object(map) => match map.get("t").and_then(Value::as_str) {
            Some("Str") => out.push_str(map.get("c").and_then(Value::as_str).unwrap_or("")),
            Some("Space" | "SoftBreak" | "LineBreak") => out.push(' '),
            _ => {
                if let Some(c) = map.get("c") {
                    collect_text(c, out);
                }
            }
        },
        _ => {}
    }
}
