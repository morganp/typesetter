# Research: render engine and interface

Date: 2026-12-08. Machine: macOS arm64.

Four engines were each run against the same five fixtures in `fixtures/` by separate evaluators. A fifth evaluator read the Claude Code and MCP documentation on how to expose the tool. Raw outputs, themes, probe files and scripts are under `scratch/<engine>/`.

## Caveats

- The four engine evaluations ran at the same time, so the machine was heavily loaded (load average 25 to 116). Timings are inflated and noisy, by up to 2x between passes. Treat them as a ranking, not as benchmarks. Rerun on a quiet machine before quoting any number.
- "Verified" below means the evaluator ran it. "Inferred" means it was not run.
- Versions: typst 0.15.1, pandoc 3.14, tectonic 0.17.0, weasyprint 70.0, Chrome 158.

## Engine comparison

| | Typst | WeasyPrint | Headless Chrome | Pandoc + Tectonic |
|---|---|---|---|---|
| All fixtures render | Yes | Yes | Yes | Yes, but glyphs silently missing by default |
| Small doc, warm | 240 to 630 ms | 1.4 to 3.1 s | 220 to 530 ms with a browser kept warm; 1.1 to 1.7 s per CLI call | 1.4 to 1.8 s plain, 3.4 to 5.0 s themed |
| Long doc (68 KB), warm | 0.6 to 1.4 s | 3.3 to 3.7 s | 0.3 s warm browser; 1.5 s CLI | 1.7 s plain, 5.4 s themed |
| First run | 1.6 s | 2.6 s import | 0.5 s browser launch | 102 s (bundle download) |
| Math | Good | Poor: MathML not laid out; SVG pre-render workaround | Good (KaTeX or MathML) | Best |
| Footnotes at page foot | Yes | Yes | No, endnotes only | Yes |
| TOC with page numbers | Yes | Yes | No (links only) | Yes |
| Table header repeats on page break | Yes | Yes | Yes | Yes |
| Wide table | Fits after a flag fix | Fits by wrapping | Fits by wrapping | Columns overlap |
| Long code lines | Wrap | Wrap | Wrap | Run off page without an extra package |
| CJK, Cyrillic, symbols | Yes, with an explicit fallback font list | Yes | Yes | Only with manual fonts and a Lua filter |
| Colour emoji | Yes | Yes | Yes | No |
| Caller styling model | Structured options into a Typst theme | CSS, caller stylesheet stacks on base | CSS, caller style block | LaTeX and YAML defaults |
| Deterministic output | Yes with a pinned timestamp | Yes with no knobs | Only after rewriting dates in the PDF | Only with two-step build and pinned fonts |
| Safe by default | Mostly: file reads confined by `--root`, no shell | No | No | No |
| Safe after lockdown (verified) | Yes | Yes | Yes for the probes tried, residual browser risk | No: file read and write still possible through math |
| Footprint | typst 45 MB (plus pandoc 291 MB if used) | 450 MB of Homebrew dependencies | Chrome 755 MB, up to 1.7 GB RAM peak | pandoc 277 MB, tectonic 19 MB, 47 MB cache |
| Evaluator scores (quality, speed, styling, safety, integration) | 4, 4, 5, 3 to 4, 4 | 4, 3, 5, 3 to 4, 4 | 4, 3, 5, 2 to 3.5, 3 | 4, 2, 4, 2, 2 |

## Per engine notes

### Typst

Two routes were tested: pandoc to Typst markup then `typst compile`, and the `cmarker` Typst package with no pandoc.

- With a 50-line theme the output is good: justified and hyphenated text, page-foot footnotes, native syntax highlighting, PNG, SVG, math, colour emoji.
- Pandoc defaults produce broken output. All four problems have verified fixes:
  - A 50-row table sits in an unbreakable figure and overprints. Fix: `show figure: set block(breakable: true)`.
  - Wide table cells overlap. Fix: `--columns=10000`.
  - `C:\path\to\file` is mangled and `@bob` aborts with a bibliography error. Fix: read as `gfm+tex_math_dollars+definition_lists+yaml_metadata_block` instead of `markdown`.
- Korean and the checkbox glyph were tofu until an explicit fallback font list was set.
- A missing image aborts the whole render.
- The `cmarker` route has no definition lists or figure captions.
- Determinism: `--creation-timestamp 0` or `SOURCE_DATE_EPOCH` gives identical sha256.
- Safety:
  - `--root` blocks `/etc/passwd` and `../../` paths. Files inside the root are readable, so each job needs its own root.
  - Pandoc raw Typst blocks execute, and can import packages from the network. Pandoc `--sandbox` does not strip them. The gfm reader or `-raw_attribute` does.
  - `pandoc --pdf-engine=typst` fetched a remote image even with `--sandbox`. The two-step route did not.
  - Typst cannot run shell commands. It has no offline flag, and timeouts are still needed (inferred).
- Packages (`cmarker`, `mitex`, 748 KB) work offline from a vendored cache.
- The `typst` and `typst-pdf` Rust crates can be embedded by implementing `World`, which gives full control of file, font and package access. The API changes between 0.x releases. This was not built or tested.

### WeasyPrint

Two routes were tested: pandoc to HTML, and markdown-it-py with Pygments.

- Output quality matches Typst except for math.
- Math: `--math-method=mathml` output is flattened to plain text. Pre-rendering to SVG with ziamath works in the Python route, with slightly off inline baselines.
- About 1 s minimum per CLI call. In-process it is 1.3 s for a small doc after a 2.6 s import.
- Styling is the easiest of the four for a calling agent: its CSS is one more stylesheet.
- Byte-identical output with no configuration.
- Safety: the default CLI fetched remote URLs and embedded a local file into the PDF through `<link rel=attachment>`. A `URLFetcher` subclass that allows only `data:` and images under one directory blocked every probe. Raw HTML must also be disabled or sanitised.
- `pip install weasyprint` still needs `brew install pango` (inferred).

### Headless Chrome

Two routes were tested: the Chrome CLI with pandoc HTML, and Node (puppeteer-core, markdown-it, KaTeX) with a reused browser.

- Fast only when a browser is kept warm. A CLI or a per-session stdio server does not give that.
- The CLI route was flaky under load: some runs took 13 s and a few exited nonzero.
- No page-foot footnotes and no TOC page numbers (`target-counter()` unsupported).
- Produces tagged PDFs with a heading outline.
- Determinism needs a date rewrite inside the PDF. Output is not guaranteed stable across Chrome versions (inferred).
- Safety: the naive route ran scripts, leaked a local file, printed `/etc/passwd` and fired remote requests. The locked-down Node route (JavaScript off, CSP, request interceptor serving one directory) had zero leaks in 7 probes. A full browser parsing hostile input keeps residual risk.

### Pandoc + Tectonic

- Best typography and math.
- The default font silently drops Greek, Cyrillic, CJK, symbols and emoji while exiting 0. Fixing it needs manual fonts and a Lua fallback filter. Emoji stayed unfixed.
- Slowest once themed: 3.4 to 5.4 s.
- Safety could not be closed with flags: with raw TeX disabled, `--sandbox` and `--untrusted`, math still read and wrote an absolute-path file. `\def\x{\x}\x` hangs forever. Only an OS sandbox blocked the read.
- Offline use needs a cache pre-warmed with every package and font size each theme uses.

## Interface findings

From the Claude Code and MCP documentation.

| Option | Reach | Context cost | Notes |
|---|---|---|---|
| CLI through Bash | Any agent with Bash on this machine | None | Simplest to test |
| Personal skill in `~/.claude/skills/` | All Claude Code projects on this machine, including subagents | Description only | Can bundle scripts. Not available in cloud sessions |
| Stdio MCP server, user scope | All Claude Code projects on this machine. Subagents inherit it | Low: tool schemas are deferred by default | Process is started per session, not a daemon |
| Remote HTTPS MCP server | claude.ai and cloud sessions | Same | Separate public deployment. Must return bytes or a URL |

- Return a file path, not PDF bytes. Text results over 50,000 characters are saved to disk and replaced by a path, and the default MCP output cap is 25,000 tokens.
- Pass markdown as a file path. No input size limit was found in the docs (unconfirmed).
- TypeScript, Python and Rust MCP SDKs are all Tier 1.
- Unconfirmed: how Claude Code treats a returned PDF blob or resource link, and whether Claude Desktop supports skills.

## Not tested

- A native Rust markdown parser (comrak or pulldown-cmark) emitting Typst markup.
- Embedding the `typst` crate.
- Python PDF libraries (reportlab, fpdf2) and Prince. Dropped as candidates: they need a hand-built layout layer or a commercial licence.
- Bundled fonts. Every engine used macOS system fonts, so output is not yet portable across machines.
- Timings on a quiet machine.
