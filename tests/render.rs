//! End to end tests. They need `pandoc`, `typst`, `pdftotext` and `pdfinfo` on PATH.
//!
//! Checks are on page count and extracted text, plus byte equality between two
//! runs of the same input. They never compare against stored PDF bytes, which
//! would change with every Typst or font update.

use std::path::{Path, PathBuf};
use std::process::Command;
use typesetter::{Options, PageSize, Rendered, Template, render};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn render_fixture(name: &str, opts: &Options) -> Rendered {
    let dir = fixtures();
    let md = std::fs::read_to_string(dir.join(name)).unwrap();
    render(&md, Some(&dir), opts).unwrap()
}

fn tool(name: &str, pdf: &[u8], args: &[&str]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.pdf");
    std::fs::write(&path, pdf).unwrap();
    let out = Command::new(name)
        .args(args)
        .arg(&path)
        .args(if name == "pdftotext" { vec!["-"] } else { vec![] })
        .output()
        .unwrap_or_else(|_| panic!("{name} must be installed to run these tests"));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn text(pdf: &[u8]) -> String {
    tool("pdftotext", pdf, &[])
}

#[test]
fn prose() {
    let r = render_fixture("01-prose.md", &Options::default());
    assert_eq!(r.pages, 1);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    let t = text(&r.pdf);
    for needle in [
        "Quarterly Engineering Report",
        "Example Agent",
        "The footnote text",
        "Definition list entry",
        "Page 1 of 1",
    ] {
        assert!(t.contains(needle), "missing {needle:?}");
    }
}

#[test]
fn tables_break_across_pages() {
    let r = render_fixture("02-tables.md", &Options::default());
    assert!(r.pages >= 2);
    let t = text(&r.pdf);
    // First and last rows of the 50 row table both survive.
    assert!(t.contains("Widget A") && t.contains("Gadget X"));
    // The header row repeats on each page the table touches.
    assert!(t.matches("Unit price").count() >= 2);
}

#[test]
fn code() {
    let r = render_fixture("03-code.md", &Options::default());
    let t = text(&r.pdf);
    assert!(t.contains("always_ff"));
    // The end of the 170 character line is on the page, so it wrapped.
    assert!(t.contains("END"));
    assert!(t.contains("\\backslash $dollar #hash"));
}

#[test]
fn images_math_unicode() {
    let r = render_fixture("04-mixed.md", &Options::default());
    // Both images load. The only warning is the raw HTML notice.
    assert_eq!(r.warnings.len(), 1, "{:?}", r.warnings);
    assert!(r.warnings[0].contains("raw HTML"));
    let t = text(&r.pdf);
    for needle in [
        "Привет",
        "日本語",
        "한국어",
        "C:\\path\\to\\file",
        "snake_case_name",
        "Raw HTML block.",
    ] {
        assert!(t.contains(needle), "missing {needle:?}");
    }
    let images = tool("pdfimages", &r.pdf, &["-list"]);
    assert!(images.lines().count() > 2, "no raster image embedded");
}

#[test]
fn long_document() {
    let r = render_fixture("05-long.md", &Options::default());
    assert!(r.pages > 15);
    assert!(text(&r.pdf).contains("Section 40"));
}

#[test]
fn same_input_same_bytes() {
    let a = render_fixture("04-mixed.md", &Options::default());
    let b = render_fixture("04-mixed.md", &Options::default());
    assert!(a.pdf == b.pdf, "two renders of the same input differ");
}

#[test]
fn options_change_the_output() {
    let opts = Options {
        template: Template::Plain,
        page: PageSize::Letter,
        landscape: true,
        margin: Some("1in".into()),
        font_size: Some(12.0),
        toc: true,
        numbered: true,
        title: Some("Override Title".into()),
        author: Some("Someone Else".into()),
        header: Some("{title} | {author}".into()),
        footer: Some("{page}/{pages}".into()),
        ..Options::default()
    };
    let r = render_fixture("05-long.md", &opts);
    let info = tool("pdfinfo", &r.pdf, &[]);
    assert!(info.contains("792 x 612"), "not landscape letter: {info}");
    assert!(info.contains("Override Title"));
    let t = text(&r.pdf);
    assert!(t.contains("Contents"));
    assert!(t.contains("Someone Else"));
    assert!(t.contains(&format!("2/{}", r.pages)));
    assert!(t.contains("1.1"), "headings are not numbered");
}

#[test]
fn rejects_bad_input() {
    let bad = Options {
        accent: Some("javascript".into()),
        ..Options::default()
    };
    assert!(render("# x", None, &bad).is_err());

    let small = Options {
        max_input_bytes: 10,
        ..Options::default()
    };
    let err = render("# a long enough document", None, &small).unwrap_err();
    assert!(err.to_string().contains("byte limit"));
}

/// Untrusted markdown must not read files outside the resource directory,
/// fetch anything, or run Typst code.
#[test]
fn untrusted_markdown_is_contained() {
    let tmp = tempfile::tempdir().unwrap();
    let res = tmp.path().join("res");
    std::fs::create_dir(&res).unwrap();
    std::fs::write(tmp.path().join("secret.txt"), "CANARY-OUTSIDE").unwrap();
    std::fs::write(res.join("inside.txt"), "CANARY-INSIDE").unwrap();
    let png = fixtures().join("img/gradient.png");
    std::fs::copy(&png, tmp.path().join("outside.png")).unwrap();
    std::fs::copy(&png, res.join("ok.png")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(tmp.path().join("outside.png"), res.join("link.png")).unwrap();

    let md = r#"# Probe

![abs](/etc/passwd)
![up](../secret.txt)
![up image](../outside.png)
![symlink](link.png)
![remote](https://example.invalid/x.png)
![text file](inside.txt)
![fine](ok.png)

```{=typst}
#read("inside.txt")
```

`#read("inside.txt")`{=typst}

#read("inside.txt") and #import "@preview/cmarker:0.1.10"

<img src="file:///etc/passwd"><script>1</script>

$$\text{#read("inside.txt")}$$
"#;
    let r = render(md, Some(&res), &Options::default()).unwrap();
    let skipped = r.warnings.iter().filter(|w| w.contains("skipped")).count();
    let expected = if cfg!(unix) { 6 } else { 5 };
    assert_eq!(skipped, expected, "{:?}", r.warnings);
    for reason in ["outside the resource directory", "remote", "not a supported image type"] {
        assert!(r.warnings.iter().any(|w| w.contains(reason)), "no warning about {reason}");
    }

    let t = text(&r.pdf);
    assert!(!t.contains("CANARY"), "file contents reached the PDF:\n{t}");
    assert!(!t.contains("root:"), "/etc/passwd reached the PDF");
    // The Typst code is printed as text, not run.
    assert!(t.contains("#read("));
    assert!(t.contains("[image not available: abs]"));

    // Without a resource directory nothing loads at all.
    let r = render("![fine](ok.png)", None, &Options::default()).unwrap();
    assert_eq!(r.warnings.len(), 1);
}

fn have(tool: &str) -> bool {
    Command::new(tool).arg("--version").output().is_ok() || Command::new(tool).arg("-V").output().is_ok()
}

#[test]
fn diagram_blocks() {
    let md = "# D\n\n```dot\ndigraph { alpha -> beta }\n```\n\n```dot\ndigraph { broken ->\n```\n\n\
              ```dot\ndigraph { a [image=\"/etc/passwd\"]; b [label=<<img src=\"/etc/hosts\"/>>] }\n```\n\n\
              ```wavedrom\n{signal:[{name:\"clk\",wave:\"p...\"}]}\n```\n";
    assert!(have("dot"), "graphviz must be installed to run this test");
    let r = render(md, None, &Options::default()).unwrap();
    let left: Vec<_> = r.warnings.iter().filter(|w| w.contains("left as a code block")).collect();
    // The broken graph and the graph that references files both stay as code.
    let expected = if have("wavedrom-cli") { 2 } else { 3 };
    assert_eq!(left.len(), expected, "{:?}", r.warnings);
    assert!(left.iter().all(|w| !w.contains("typesetter-")), "temp path leaked: {left:?}");
    let t = text(&r.pdf);
    assert!(t.contains("alpha") && t.contains("beta"));
    assert!(t.contains("broken ->"), "failed diagram source is not shown");
    assert!(!t.contains("Figure 1"), "empty caption is shown");
    assert!(!t.contains("root:"));

    // Switched off, every block is code and no tool runs.
    let off = Options { diagrams: false, ..Options::default() };
    let r = render(md, None, &off).unwrap();
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    assert!(text(&r.pdf).contains("digraph { alpha -> beta }"));
}

fn pdf_fonts(pdf: &[u8]) -> String {
    tool("pdffonts", pdf, &[])
}

/// With the bundled fonts installed, nothing comes from the system.
#[test]
fn bundled_fonts_only() {
    let dir = typesetter::fonts::default_dir().unwrap();
    assert!(
        typesetter::fonts::is_installed(&dir),
        "run `typesetter fonts install` before the tests"
    );
    let r = render_fixture("04-mixed.md", &Options::default());
    let fonts = pdf_fonts(&r.pdf);
    for family in ["LibertinusSerif", "NotoSansJP", "NotoSansKR", "NotoSansSymbols2", "NotoColorEmoji"] {
        assert!(fonts.contains(family), "{family} not used:\n{fonts}");
    }
    for system in ["Hiragino", "Apple", "Helvetica", "Songti", "PingFang"] {
        assert!(!fonts.contains(system), "system font {system} used:\n{fonts}");
    }

    // A font outside the bundled set is reported, and allowed with system_fonts.
    let other = Options { font: Some("No Such Font 123".into()), ..Options::default() };
    let r = render("text", None, &other).unwrap();
    assert!(r.warnings.iter().any(|w| w.contains("unknown font family") && w.contains("--system-fonts")));

    let sans = Options { font: Some("Noto Sans".into()), ..Options::default() };
    let r = render("text **bold** *italic*", None, &sans).unwrap();
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
    assert!(pdf_fonts(&r.pdf).contains("NotoSans-Bold"));
}

/// Without the bundled fonts the render still works and says so.
#[test]
fn missing_font_dir_falls_back() {
    let empty = tempfile::tempdir().unwrap();
    let opts = Options { font_dir: Some(empty.path().to_path_buf()), ..Options::default() };
    let r = render("# Hello", None, &opts).unwrap();
    assert!(r.warnings.iter().any(|w| w.contains("typesetter fonts install")));
    assert!(text(&r.pdf).contains("Hello"));
}
