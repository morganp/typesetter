# typesetter

Render markdown to PDF. Built for other agents to call: markdown and a few rendering options go in, a PDF path and a JSON result come out.

Engine: [Typst](https://typst.app), with pandoc as the markdown front end. See `docs/research.md` for why.

## Install

```bash
brew install typst pandoc
cargo install --path .
```

Tests also need `poppler` (`pdftotext`, `pdfinfo`, `pdfimages`).

## Use

```bash
typesetter render report.md
# {"bytes":43464,"pages":1,"path":"/abs/path/report.pdf","warnings":[]}

typesetter render report.md -o out/report.pdf --page letter --toc --numbered
cat notes.md | typesetter render - -o notes.pdf
```

- Output defaults to the input path with a `.pdf` extension. `-o` is required with stdin.
- On success the JSON result is the only thing on stdout. On failure the exit code is 1 and the error is on stderr.
- `warnings` lists things that did not stop the render: skipped images, dropped raw HTML, Typst warnings. Check it.

### Options

| Flag | Meaning | Default |
|---|---|---|
| `--template report\|plain` | `report` has an accent colour and running header. `plain` is black and white | `report` |
| `--page a4\|letter` | Paper size | `a4` |
| `--landscape` | Landscape orientation | off |
| `--margin 20mm` | Page margin: `mm`, `cm`, `in` or `pt` | about 22mm |
| `--font NAME` | Body font family (must be installed) | Libertinus Serif |
| `--mono-font NAME` | Code font family | DejaVu Sans Mono |
| `--font-size 11` | Body size in points | 10.5 |
| `--accent '#1c6b72'` | Heading and link colour | teal |
| `--toc` | Table of contents | off |
| `--numbered` | Numbered headings | off |
| `--title`, `--author`, `--date` | Override YAML front matter | front matter |
| `--header`, `--footer` | Running text, see below | `{title} \| {date}`, `Page {page} of {pages}` |
| `--resource-dir DIR` | Only directory images load from | the input file's directory |
| `--timeout 60` | Seconds allowed per pandoc or typst run | 60 |

Header and footer strings take `{page}`, `{pages}`, `{title}`, `{author}` and `{date}`. Split left, centre and right parts with `|`. Pass an empty string to remove the band.

### Markdown supported

GitHub flavoured markdown plus YAML front matter (`title`, `author`, `date`), footnotes, definition lists, task lists and `$...$` / `$$...$$` math. Code blocks are syntax highlighted.

## Untrusted input

Markdown is treated as untrusted.

- Images load only from the resource directory, after symlinks and `..` are resolved. Remote URLs, other paths and non-image files become a `[image not available]` placeholder and a warning.
- Raw HTML is not rendered. Its text is kept and its markup dropped.
- Typst code in the markdown is printed as text, never run.
- Each render compiles in its own temporary directory, which is the only place Typst may read.
- Input is capped at 5 MB and each subprocess has a timeout.

## Known limits (0.1.0)

- Fallback fonts for CJK, symbols and emoji are system fonts, so output is identical across runs on one machine but not yet across machines.
- Missing glyphs are not reported.
- Wide tables fit the page by wrapping, which can leave narrow columns. Try `--landscape`.
- No custom templates yet.

## Develop

```bash
cargo test
```

`assets/theme.typ` is the theme and `assets/template.typ` the pandoc template. Both are compiled into the binary.
