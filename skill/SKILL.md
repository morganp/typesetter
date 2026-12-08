---
name: typesetter
description: Render a markdown file to a typeset PDF with the local `typesetter` CLI. Use this whenever the user wants a PDF made from markdown, notes, a report, a write-up or any document you have written or can write as markdown ("make this a PDF", "export to PDF", "give me a printable version", "typeset this"). Also use it when a PDF should contain diagrams written as code: mermaid, graphviz dot, wavedrom timing diagrams, fretdrom chord or scale charts, or drumdrom drum patterns. Not for reading, merging, splitting or filling in existing PDF files.
---

# typesetter

`typesetter` turns a markdown file into a PDF. Write the content as markdown, run one command, read the JSON it prints.

## Render

```bash
typesetter render report.md
```

```json
{"bytes":43464,"pages":1,"path":"/abs/path/report.pdf","warnings":[]}
```

- The PDF is written next to the input with a `.pdf` extension. Use `-o out.pdf` to put it elsewhere.
- Read the JSON. Tell the user the `path`. If `warnings` is not empty, something in the document did not render as written: fix it and render again, or tell the user what was left out.
- A failed render exits 1 with the reason on stderr and writes no PDF.
- If the command is not found, try `~/.local/bin/typesetter`.

Write the markdown to a file first. Put it where the user would expect the document to live, not in a temporary directory, unless they only want the PDF.

## What the markdown can contain

GitHub flavoured markdown: headings, tables, fenced code with syntax highlighting, task lists, footnotes (`[^1]`), definition lists, and math as `$inline$` and `$$display$$` in LaTeX syntax.

A YAML block at the top sets the title block:

```markdown
---
title: Quarterly Report
author: Platform Team
date: 2026-12-08
---
```

With a `title` set, do not repeat it as a `#` heading on the first line, or it appears twice.

Raw HTML is not rendered. Use markdown.

## Images

Images load only from the markdown file's own directory and below. Use relative paths such as `![Chart](img/chart.png)`. Supported: png, jpg, gif, svg, webp.

Paths that climb out with `../`, absolute paths elsewhere and URLs are refused: the PDF shows `[image not available]` and a warning is returned. Copy the image beside the markdown first, or pass `--resource-dir DIR` and write paths relative to that directory.

## Diagrams

A fenced code block in one of these languages is drawn as a diagram:

| Fence | Draws |
|---|---|
| `mermaid` | flowcharts, sequence diagrams, and the other Mermaid types |
| `dot` or `graphviz` | Graphviz graphs |
| `wavedrom` | digital timing diagrams (WaveJSON) |
| `fretdrom` | guitar chord charts, scale boxes, tablature |
| `drumdrom` | drum patterns as percussion notation |

````markdown
```dot
digraph { rankdir=LR; Markdown -> Typst -> PDF }
```
````

- The fence language must be exactly one of those words.
- A diagram with an error stays in the PDF as a code block and adds a warning that quotes the tool's error. Fix the source and render again.
- A warning that a tool "could not start" means it is not installed here. Tell the user; do not try to install it.
- Each mermaid diagram adds about two seconds. The others are fast.

## Options

Add these only when the user asks for something other than the default look.

| Flag | Effect |
|---|---|
| `--toc` | table of contents |
| `--numbered` | numbered headings |
| `--page letter` | US Letter instead of A4 |
| `--landscape` | landscape pages. Good for wide tables |
| `--margin 15mm` | page margin (`mm`, `cm`, `in`, `pt`) |
| `--template plain` | black and white, no running header |
| `--font "Noto Sans"` | sans body text. Default is Libertinus Serif |
| `--font-size 11` | body size in points |
| `--accent '#b5541c'` | heading and link colour |
| `--title`, `--author`, `--date` | override the YAML block |
| `--header TEXT`, `--footer TEXT` | running text. Placeholders `{page} {pages} {title} {author} {date}`, parts split by `\|`, `""` for none |
| `--no-diagrams` | leave diagram blocks as code |

Fonts available: Libertinus Serif, Noto Sans, New Computer Modern, and DejaVu Sans Mono for code. Any other font needs `--system-fonts` and must be installed on the machine.

`typesetter render --help` lists everything.

## Checking the result

The JSON gives the page count. To look at a page, convert it to an image and read that:

```bash
pdftoppm -png -r 60 -f 1 -l 1 report.pdf /tmp/report-page
```

Do this when layout matters (wide tables, diagrams, a cover page), not for every render.
