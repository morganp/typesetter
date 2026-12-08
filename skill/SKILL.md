---
name: typesetter
description: Render markdown to a designed, typeset PDF with the local `typesetter` CLI: named styles, cover pages, callouts, metric cards and columns. Use this whenever the user wants a PDF made from markdown, notes, a report, a write-up or any document you have written or can write as markdown ("make this a PDF", "export to PDF", "give me a printable version", "typeset this"). Also use it when a PDF should contain diagrams written as code: mermaid, graphviz dot, wavedrom timing diagrams, fretdrom chord or scale charts, or drumdrom drum patterns. Not for reading, merging, splitting or filling in existing PDF files.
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

## Making it look good

Pick a style. One word sets layout, colours and fonts that were chosen to work together:

```bash
typesetter render report.md --style aurora
```

| Style | Look | Use for |
|---|---|---|
| `aurora` | purple and amber on cream, display serif headings | reports, briefs, anything for a wider audience |
| `ember` | burnt orange and teal, serif throughout | long reads, essays, proposals |
| `slate` | dark slate, teal and amber, geometric headings | product updates, technical summaries |
| `plex` | engineering blue, one sans family, numbered sections | specs, design documents, runbooks |
| `journal` | classic book page, oxblood accents, numbered | papers, formal reports |
| `mono` | black and white | anything that will be printed or photocopied |

- `typesetter styles list` shows these plus any the user has made. If the user has their own style, prefer it.
- A document can carry its style in the YAML block (`style: aurora`), so it renders the same way every time.
- If the user gave no steer, use `aurora` for documents meant to be read by others and no style for quick working notes.
- Do not pick colours or fonts one by one unless asked. The styles are the tested combinations.

Then shape the content with layout blocks. These are what turn a plain page into a designed one:

```markdown
---
title: Quarterly Report
subtitle: Delivery, reliability and what comes next
author: Platform Team
date: 8 December 2026
style: aurora
cover: true
---

# Summary

::: lead
One or two sentences that say what the document concludes.
:::

::: cards
- **3** services shipped
- **−34%** p99 latency
- **99.97%** availability
:::

:::: columns
::: column
Text on the left.
:::
::: column
::: {.callout kind="warning" title="Decision needed"}
Something the reader must act on.
:::
:::
::::

::: {.pullquote by="Search team lead"}
A sentence worth lifting out.
:::
```

| Block | Use |
|---|---|
| `::: lead` | the opening summary, set larger |
| `::: cards` | 2 to 4 headline numbers. A list where each item is `**figure** short label` |
| `:::: columns` with `::: column` inside | two or three side by side blocks. Note the extra colon on the outer fence |
| `::: {.callout title="..."}` | a boxed note. `kind` is `note`, `tip`, `important`, `warning` or `caution` |
| `> [!NOTE]` | GitHub alert syntax, same result as a callout |
| `::: {.pullquote by="..."}` | a quotation set large |
| `::: pagebreak` then `:::` | start a new page |

Design guidance:

- `cover: true` suits documents of three pages or more that someone else will read. Skip it for short notes. It needs a `title`; add a `subtitle`.
- Open with a `lead`, and put the numbers that matter in `cards` directly under it. Readers should get the point from the first half page.
- One callout per page at most. A page of callouts emphasises nothing.
- Use `#` for the few major parts and `##` for sections. In the designed styles `#` is a large display heading.
- Keep tables narrow: short headers, numbers right aligned (`---:`). Move long prose out of tables.
- `subtitle` in the YAML block sets a line under the title, on the cover or the title block. `author` is printed as given, so write `Platform Team` or `Attendees: Ana, Raj`, not a bare list of names.
- Tables are centred on the page. Put a table in a `column` if it should sit beside text.
- Diagram colours do not follow the style. Leave diagrams in their default colours unless the user asks; do not hand pick colours to match.
- A cover image is optional: `cover-image: img/cover.png` in the YAML block, with the image beside the markdown.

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
| `--style NAME` | a whole look, see above |
| `--cover` | cover page |
| `--template plain` | black and white, no running header |
| `--font "Inter"`, `--heading-font "Fraunces"` | override the style's fonts |
| `--font-size 11` | body size in points |
| `--accent '#b5541c'`, `--accent2`, `--ink`, `--paper` | override the style's colours |
| `--title`, `--author`, `--date` | override the YAML block |
| `--header TEXT`, `--footer TEXT` | running text. Placeholders `{page} {pages} {title} {author} {date}`, parts split by `\|`, `""` for none |
| `--no-diagrams` | leave diagram blocks as code |

Fonts available: Libertinus Serif, Source Serif 4, Fraunces, DM Serif Display, New Computer Modern, Inter, IBM Plex Sans, Space Grotesk, Noto Sans, and JetBrains Mono or DejaVu Sans Mono for code. Any other font needs `--system-fonts` and must be installed on the machine.

An option given on the command line overrides the style, so `--style aurora --accent '#0a7f5a'` keeps everything else from aurora.

`typesetter render --help` lists everything.

## Checking the result

The JSON gives the page count. To look at a page, convert it to an image and read that:

```bash
pdftoppm -png -r 60 -f 1 -l 1 report.pdf /tmp/report-page
```

Do this when layout matters (wide tables, diagrams, a cover page), not for every render.
