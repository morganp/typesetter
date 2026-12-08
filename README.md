# typesetter

Render markdown to PDF. Built for other agents to call: markdown and a few rendering options go in, a PDF path and a JSON result come out.

Engine: [Typst](https://typst.app), with pandoc as the markdown front end. See `docs/research.md` for why.

## Install

```bash
brew install typst pandoc
cargo install --path . --root ~/.local   # puts typesetter in ~/.local/bin
typesetter fonts install                 # one-off, about 42 MB
```

To let Claude Code agents on this machine use it, install the skill:

```bash
mkdir -p ~/.claude/skills/typesetter && cp skill/SKILL.md ~/.claude/skills/typesetter/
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

### MCP server

`typesetter mcp` serves the Model Context Protocol on stdin and stdout, with one tool, `render_pdf`. It takes the same options as the CLI.

Register it with Claude Code for every project on this machine:

```bash
claude mcp add --scope user typesetter \
  --env TYPESETTER_FRETDROM=/path/to/fretdrom/bin/cli.js \
  --env TYPESETTER_DRUMDROM=/path/to/drumdrom/bin/cli.js \
  -- ~/.local/bin/typesetter mcp
```

The `--env` lines are only needed for diagram tools that are not on PATH.

| Argument | Meaning |
|---|---|
| `markdown_path` | Absolute path of the markdown file. Give this or `markdown` |
| `markdown` | Markdown text, inline |
| `output_path` | Absolute path for the PDF |
| `resource_dir` | Absolute path of the directory images load from |
| the rest | `template`, `page`, `landscape`, `margin`, `font`, `mono_font`, `font_size`, `accent`, `toc`, `numbered`, `title`, `author`, `date`, `header`, `footer`, `diagrams`, `system_fonts` |

- The result is the same JSON as the CLI (`path`, `pages`, `bytes`, `warnings`), as text and as structured content. The PDF itself is not sent back: the caller reads it from `path`.
- Without `output_path`, the PDF goes beside `markdown_path`. For inline markdown it goes to `$TYPESETTER_OUTPUT_DIR`, else `~/Documents/typesetter/`, named from the title plus a short content hash.
- Paths must be absolute, since the server's working directory is whatever the client started it in.
- A failed render comes back as a tool error with the reason. The server keeps running.
- This server assumes it shares a filesystem with its caller. It reads and writes any path the user can. Do not expose it over a network as it is.

### Styles

A style sets layout, colours and fonts in one word:

```bash
typesetter render report.md --style aurora
typesetter styles list            # names and descriptions, as JSON
typesetter styles show aurora     # the TOML behind it
```

Built in: `aurora`, `ember`, `slate`, `plex` (designed `modern` layout), `journal` (classic serif), `mono` (black and white). `examples/styled/` holds one document rendered in each.

To define your own once and reuse it by name, save a file in the style directory (`typesetter styles list` prints it as `user_dir`):

```bash
typesetter styles show aurora > ~/.config/typesetter/styles/acme.toml   # then edit
typesetter render report.md --style acme
```

```toml
description = "Acme house style"
template = "modern"            # report, plain or modern

[colors]
ink = "#1d2433"                # text
accent = "#0a7f5a"             # headings, links, cover band
accent2 = "#e08a2c"            # highlight
paper = "#f3f6f4"              # tint behind cards, code and table rows

[fonts]
heading = "Space Grotesk"
body = "Inter"
mono = "JetBrains Mono"

[page]
size = "a4"                    # a4 or letter
margin = "22mm"

[text]
size = 9.5

[layout]
toc = false
numbered = false
cover = true
footer = "{page} / {pages}"
```

Every key is optional. A document can name its style in front matter (`style: acme`). Order of precedence: command line flag, then style, then template default. `--style ./file.toml` uses a file directly.

### Layout blocks

Fenced blocks add designed elements to plain markdown. See `examples/styled/report.md`.

| Block | Result |
|---|---|
| `::: lead` | opening paragraph, set larger |
| `::: cards` with a list of `**figure** label` items | row of metric cards |
| `:::: columns` holding `::: column` blocks | side by side columns |
| `::: {.callout kind="warning" title="..."}` | boxed note. Kinds: note, tip, important, warning, caution |
| `> [!NOTE]` | GitHub alert, same as a callout |
| `::: {.pullquote by="..."}` | large quotation with attribution |
| `::: pagebreak` | new page |

Front matter: `subtitle`, `cover: true`, `cover-image: path` (same image rules as the body), `style`.

### Options

| Flag | Meaning | Default |
|---|---|---|
| `--style NAME\|FILE` | A whole look, see Styles | none |
| `--template report\|plain\|modern` | `report` has an accent colour and running header. `plain` is black and white. `modern` is the designed layout | `report` |
| `--cover` | Cover page. Needs a title | off |
| `--page a4\|letter` | Paper size | `a4` |
| `--landscape` | Landscape orientation | off |
| `--margin 20mm` | Page margin: `mm`, `cm`, `in` or `pt` | about 22mm |
| `--font NAME` | Body font family, see Fonts | Libertinus Serif |
| `--heading-font NAME` | Heading font family | the body font, or the template's |
| `--mono-font NAME` | Code font family | DejaVu Sans Mono |
| `--system-fonts` | Also use fonts installed on this machine | off |
| `--font-dir DIR` | Where the bundled fonts are | see Fonts |
| `--font-size 11` | Body size in points | 10.5 |
| `--accent '#1c6b72'` | Main colour: headings, links | teal |
| `--accent2`, `--ink`, `--paper` | Highlight, text and tint colours | per template |
| `--toc` | Table of contents | off |
| `--numbered` | Numbered headings | off |
| `--title`, `--subtitle`, `--author`, `--date` | Override YAML front matter | front matter |
| `--header`, `--footer` | Running text, see below | `{title} \| {date}`, `Page {page} of {pages}` |
| `--resource-dir DIR` | Only directory images load from | the input file's directory |
| `--timeout 60` | Seconds allowed per pandoc or typst run | 60 |

Header and footer strings take `{page}`, `{pages}`, `{title}`, `{author}` and `{date}`. Split left, centre and right parts with `|`. Pass an empty string to remove the band.

### Markdown supported

GitHub flavoured markdown plus YAML front matter (`title`, `author`, `date`), footnotes, definition lists, task lists and `$...$` / `$$...$$` math. Code blocks are syntax highlighted.

### Fonts

Renders use a fixed font set and ignore the fonts installed on the machine, so the same markdown gives the same PDF on macOS and Linux.

| Family | Use | Source |
|---|---|---|
| Libertinus Serif | default body | inside Typst |
| Noto Sans | sans body (`--font "Noto Sans"`) | downloaded |
| New Computer Modern | LaTeX look, and math | inside Typst |
| DejaVu Sans Mono | code | inside Typst |
| Noto Sans JP, KR, SC | CJK fallback | downloaded |
| Noto Sans Symbols 2 | symbol fallback | downloaded |
| Noto Color Emoji | emoji | downloaded |

- `typesetter fonts install` downloads the seven Noto families (12 files, about 42 MB) from pinned commits and checks each file's SHA-256. `typesetter fonts status` shows where they are and what is missing.
- Location: `$TYPESETTER_FONT_DIR`, else `$XDG_DATA_HOME/typesetter/fonts`, else `~/.local/share/typesetter/fonts`.
- Rendering never downloads anything. If the fonts are not installed, the render falls back to system fonts and says so in `warnings`.
- A font outside this set needs `--system-fonts`, and the output then depends on the machine.
- Text inside SVG images and diagrams is switched to the bundled sans, serif or mono family of the same kind.
- Han characters shared between Chinese and Japanese take their Japanese shapes.

### Diagrams

Fenced code blocks in these languages are drawn as diagrams. Each needs its tool installed.

| Fence language | Tool | Found as | Override |
|---|---|---|---|
| `mermaid` | Mermaid CLI | `mmdc` | `TYPESETTER_MMDC` |
| `dot`, `graphviz` | Graphviz | `dot` | `TYPESETTER_DOT` |
| `wavedrom` | wavedrom-cli | `wavedrom-cli` | `TYPESETTER_WAVEDROM` |
| `fretdrom` | [fretdrom](https://github.com/morganp/fretdrom) | `fretdrom` | `TYPESETTER_FRETDROM` |
| `drumdrom` | [drumdrom](https://github.com/morganp/drumdrom) | `drumdrom` | `TYPESETTER_DRUMDROM` |

- Tools are looked up on PATH. Set the override variable to the full path of an executable that is not on PATH, for example `TYPESETTER_FRETDROM=/path/to/fretdrom/bin/cli.js`.
- A diagram that fails, or whose tool is missing, stays as a code block and adds a warning. The rest of the document still renders.
- `drumdrom` draws the percussion staff, and falls back to the lane chart when the staff cannot be drawn.
- Use the fence language itself: a block opened with `json5 drumdrom` is seen as `json5` and stays as code.
- Mermaid starts a headless browser, which adds about 2 s per diagram. The others take about 0.2 s.
- `--no-diagrams` leaves every block as code.

See `examples/diagrams.md`.

## Untrusted input

Markdown is treated as untrusted.

- Images load only from the resource directory, after symlinks and `..` are resolved. Remote URLs, other paths and non-image files become a `[image not available]` placeholder and a warning.
- Raw HTML is not rendered. Its text is kept and its markup dropped.
- Typst code in the markdown is printed as text, never run.
- Diagram tools parse data and do not evaluate code. Their SVG output is refused if it embeds an external image, script or HTML. Mermaid runs in a headless browser with network lookups blocked; that is still the largest attack surface here, so use `--no-diagrams` for input you trust least.
- Each render compiles in its own temporary directory, which is the only place Typst may read.
- Input is capped at 5 MB and each subprocess has a timeout.

## Known limits

- Identical output across machines is by design (fixed fonts) but has only been run on macOS so far.
- Diagram tools lay out labels using their own fonts, then the text is set in the bundled font, so a label can sit slightly off centre or run close to its box.
- Missing glyphs are not reported.
- Wide tables fit the page by wrapping, which can leave narrow columns. Try `--landscape`.
- No custom templates yet.

## Develop

```bash
typesetter fonts install   # the tests expect the bundled fonts
cargo test
```

`assets/theme.typ` is the theme and `assets/template.typ` the pandoc template. Both are compiled into the binary.

## License

MIT. See `LICENSE`. Bundled fonts are downloaded separately and carry the SIL Open Font License.
