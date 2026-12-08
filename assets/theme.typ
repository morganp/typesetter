// Typesetter base theme. Options arrive as strings via `typst compile --input key=value`.
// The Rust core validates every value before it gets here.

#let opt(key, default) = sys.inputs.at(key, default: default)
#let flag(key) = opt(key, "false") == "true"

// Replace {page} {pages} {title} {author} {date} in a format string.
#let fill(fmt, vals) = {
  let parts = ()
  let pos = 0
  for m in fmt.matches(regex("\{(page|pages|title|author|date)\}")) {
    parts.push(fmt.slice(pos, m.start))
    let v = vals.at(m.captures.at(0))
    if v != none { parts.push(v) }
    pos = m.end
  }
  parts.push(fmt.slice(pos))
  parts.join()
}

// "left | right" or "left | centre | right". A single part is placed by `single`.
#let band(fmt, vals, single: center) = {
  let cells = fmt.split("|").map(s => fill(s.trim(), vals))
  if cells.len() == 1 {
    align(single, cells.at(0))
  } else if cells.len() == 2 {
    grid(columns: (1fr, 1fr), align: (left, right), ..cells)
  } else {
    grid(columns: (1fr, 1fr, 1fr), align: (left, center, right), ..cells.slice(0, 3))
  }
}

#let theme(title: none, author: none, date: none, body) = {
  let plain = opt("template", "report") == "plain"
  let margin = float(opt("margin-pt", "62")) * 1pt
  let size = float(opt("font-size-pt", "10.5")) * 1pt
  let accent = if plain { black } else { rgb(opt("accent", "#1c6b72")) }
  let fallback = opt("fallback-fonts", "").split(",").filter(s => s != "")
  let body-font = (opt("font", "Libertinus Serif"), ..fallback)
  let mono-font = (opt("mono-font", "DejaVu Sans Mono"), ..fallback)
  let header-fmt = opt("header", if plain { "" } else { "{title} | {date}" })
  let footer-fmt = opt("footer", "Page {page} of {pages}")
  let muted = luma(100)

  // No creation date in the PDF, so the same input gives the same bytes.
  set document(date: none)
  set document(title: title) if title != none

  set page(
    paper: opt("paper", "a4"),
    flipped: flag("landscape"),
    margin: (x: margin, y: margin + 8mm),
    header: context {
      let n = counter(page).get().first()
      // The title block already heads page 1. The default header has
      // nothing to show when the document has no title and no date.
      let empty = "header" not in sys.inputs and title == none and date == none
      if header-fmt != "" and n > 1 and not empty {
        set text(8pt, fill: muted)
        let vals = (
          page: str(n), pages: str(counter(page).final().first()),
          title: title, author: author, date: date,
        )
        band(header-fmt, vals, single: left)
        v(-6pt)
        line(length: 100%, stroke: 0.4pt + luma(170))
      }
    },
    footer: context {
      if footer-fmt != "" {
        set text(8pt, fill: muted)
        let vals = (
          page: str(counter(page).get().first()), pages: str(counter(page).final().first()),
          title: title, author: author, date: date,
        )
        band(footer-fmt, vals, single: center)
      }
    },
  )

  set text(font: body-font, size: size, lang: opt("lang", "en"))
  set par(justify: true)
  set heading(numbering: "1.1") if flag("numbered")
  show heading: set text(fill: accent)
  show heading: set block(above: 1.3em, below: 0.7em)
  show link: set text(fill: accent)
  set terms(hanging-indent: 1.5em)

  // Code: wrap long lines, shade blocks.
  show raw: set text(font: mono-font, size: 0.82em)
  show raw.where(block: true): block.with(fill: luma(245), inset: 8pt, radius: 3pt, width: 100%)
  show raw.where(block: false): box.with(fill: luma(240), inset: (x: 2pt), outset: (y: 2pt), radius: 2pt)

  // Tables: pandoc wraps them in figures, which must be allowed to break across pages.
  show figure: set block(breakable: true)
  show figure.where(kind: table): set figure.caption(position: top)
  // Diagrams arrive as figures with an empty caption. Show no "Figure 1:" for those.
  show figure.where(kind: image): it => {
    if it.caption == none or it.caption.body in ([], [ ]) { align(center, it.body) } else { it }
  }
  set table(
    stroke: (x, y) => (bottom: 0.4pt + luma(180)),
    inset: 5pt,
    fill: (x, y) => if y == 0 { if plain { luma(235) } else { accent.lighten(85%) } },
  )
  show table: set text(size: 0.82em)
  show table: set par(justify: false)
  show table: set align(left)
  show table.cell.where(y: 0): set text(weight: "bold")

  show quote.where(block: true): it => block(
    stroke: (left: 2pt + accent), inset: (left: 10pt, y: 4pt), it.body,
  )
  // Images never exceed the text width.
  show image: it => layout(sz => {
    let natural = measure(it)
    if natural.width > sz.width { block(width: 100%, it) } else { it }
  })

  if title != none {
    align(center)[
      #text(1.9em, weight: "bold", fill: accent, title)
      #if author != none or date != none {
        v(-0.4em)
        text(1.05em, (author, date).filter(x => x != none).join([ · ]))
      }
    ]
    v(0.8em)
  }

  if flag("toc") {
    outline(depth: 3)
    pagebreak(weak: true)
  }

  body
}
