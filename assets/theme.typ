// Typesetter theme: three templates (report, plain, modern) and the components
// that markdown blocks map to. Options arrive as strings through
// `typst compile --input key=value`. The Rust core validates every value first.

#let opt(key, default) = sys.inputs.at(key, default: default)
#let has(key) = key in sys.inputs
#let flag(key) = opt(key, "false") == "true"

#let tpl = opt("template", "report")
#let modern = tpl == "modern"
#let plain = tpl == "plain"

// ---- palette
#let ink = rgb(opt("ink", if modern { "#1d2433" } else { "#000000" }))
#let accent = if plain and not has("accent") { black } else {
  rgb(opt("accent", if modern { "#5b3fa8" } else { "#1c6b72" }))
}
#let accent2 = if has("accent2") { rgb(opt("accent2", "")) } else if modern { rgb("#e08a2c") } else { accent }
#let paper = if has("paper") { rgb(opt("paper", "")) } else if modern { rgb("#f5f2ec") } else if plain { luma(240) } else { accent.lighten(90%) }
#let muted = ink.lighten(45%)

// ---- fonts
#let fallback = opt("fallback-fonts", "").split(",").filter(s => s != "")
#let body-family = opt("font", if modern { "Inter" } else { "Libertinus Serif" })
#let body-font = (body-family, ..fallback)
#let heading-font = (opt("heading-font", if modern { "Fraunces" } else { body-family }), ..fallback)
#let mono-font = (opt("mono-font", if modern { "JetBrains Mono" } else { "DejaVu Sans Mono" }), ..fallback)
#let size = float(opt("font-size-pt", if modern { "9.5" } else { "10.5" })) * 1pt

// ---- components. Markdown blocks such as `::: callout` are turned into calls to these.

#let callout-kinds = (
  note: (accent, "Note"),
  important: (accent, "Important"),
  tip: (rgb("#2e7d5b"), "Tip"),
  warning: (if modern { accent2 } else { rgb("#b9770e") }, "Warning"),
  caution: (rgb("#b93a32"), "Caution"),
)

#let ts-callout(kind: "note", title: none, body) = {
  let (colour, label) = callout-kinds.at(kind, default: callout-kinds.note)
  let colour = if plain { black } else { colour }
  block(
    width: 100%, above: 1.1em, below: 1.1em, inset: 10pt, radius: (right: 4pt),
    fill: if plain { luma(244) } else { colour.lighten(90%) },
    stroke: (left: 3pt + colour),
  )[
    #block(below: 0.55em, text(weight: "bold", fill: colour, if title != none { title } else { label }))
    #body
  ]
}

// Each card: a bold figure with a short label under it.
#let ts-cards(..items) = {
  let cells = items.pos().map(it => {
    set par(justify: false, leading: 0.5em)
    set text(size: 0.85em, fill: muted)
    show strong: s => block(below: 0.4em, text(size: 2.4em, weight: "bold", fill: accent, font: body-font, s.body))
    it
  })
  block(above: 1.1em, below: 1.1em,
    grid(columns: (1fr,) * calc.min(calc.max(cells.len(), 1), 4), gutter: 4mm, fill: paper, inset: 10pt, ..cells))
}

#let ts-columns(..cells) = {
  let cells = cells.pos()
  block(above: 1em, below: 1em, grid(columns: (1fr,) * calc.max(cells.len(), 1), gutter: 7mm, ..cells))
}

#let ts-pullquote(by: none, body) = block(
  width: 100%, above: 1.3em, below: 1.3em, inset: (left: 14pt, y: 2pt),
  stroke: (left: 1.5pt + accent2),
)[
  #set par(justify: false)
  #text(1.5em, font: heading-font, style: "italic", body)
  #if by != none { block(above: 0.6em, text(0.8em, fill: muted, tracking: 0.5pt, upper(by))) }
]

#let ts-lead(body) = block(below: 1.1em, {
  set par(justify: false)
  text(1.25em, fill: ink.lighten(15%), body)
})

// ---- running header and footer

// Replace {page} {pages} {title} {author} {date} in a format string.
#let fill-placeholders(fmt, vals) = {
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
  let cells = fmt.split("|").map(s => fill-placeholders(s.trim(), vals))
  if cells.len() == 1 {
    align(single, cells.at(0))
  } else if cells.len() == 2 {
    grid(columns: (1fr, 1fr), align: (left, right), ..cells)
  } else {
    grid(columns: (1fr, 1fr, 1fr), align: (left, center, right), ..cells.slice(0, 3))
  }
}

// ---- cover pages

#let cover-modern(title, subtitle, author, date, image-path) = page(margin: 0pt, fill: paper, header: none, footer: none)[
  #if image-path != none {
    place(top + left, block(width: 100%, height: 46%, clip: true, image(image-path, width: 100%, height: 100%, fit: "cover")))
  } else {
    place(top + left, rect(width: 100%, height: 46%, fill: accent))
    place(top + left, dx: 64%, dy: 27%, circle(radius: 4.2cm, fill: accent2))
  }
  #if author != none and image-path == none {
    place(top + left, dx: 20mm, dy: 22mm, text(9pt, fill: white, tracking: 2pt, weight: "bold", font: body-font, upper(author)))
  }
  #place(top + left, dx: 20mm, dy: 52%, block(width: 52%)[
    #set par(justify: false, leading: 0.5em)
    #text(34pt, weight: "bold", font: heading-font, fill: ink, title)
    #if subtitle != none { block(above: 6mm, text(12pt, fill: ink.lighten(30%), font: body-font, subtitle)) }
  ])
  #place(bottom + left, dx: 20mm, dy: -18mm, text(9pt, fill: ink.lighten(40%), font: body-font,
    (date, if image-path != none { author }).filter(x => x != none).join([#h(1em)|#h(1em)])))
]

#let cover-classic(title, subtitle, author, date, image-path) = page(header: none, footer: none)[
  #set align(center)
  #set par(justify: false)
  #v(1fr)
  #if image-path != none { block(below: 12mm, image(image-path, width: 70%)) }
  #text(28pt, weight: "bold", fill: accent, font: heading-font, title)
  #if subtitle != none { block(above: 6mm, text(14pt, fill: muted, subtitle)) }
  #v(10mm)
  #line(length: 30mm, stroke: 0.8pt + accent)
  #v(6mm)
  #text(11pt, (author, date).filter(x => x != none).join(linebreak()))
  #v(2fr)
]

// ---- the document

#let theme(title: none, subtitle: none, author: none, date: none, body) = {
  let margin = float(opt("margin-pt", if modern { "57" } else { "62" })) * 1pt
  let cover = flag("cover") and title != none
  let cover-image = if has("cover-image") { opt("cover-image", "") } else { none }
  let header-fmt = opt("header", if plain { "" } else { "{title} | {date}" })
  let footer-fmt = opt("footer", "Page {page} of {pages}")

  // No creation date in the PDF, so the same input gives the same bytes.
  set document(date: none)
  set document(title: title) if title != none
  set text(font: body-font, size: size, lang: opt("lang", "en"), fill: ink)

  if cover {
    if modern { cover-modern(title, subtitle, author, date, cover-image) } else {
      cover-classic(title, subtitle, author, date, cover-image)
    }
    counter(page).update(1)
  }

  set page(
    paper: opt("page-size", "a4"),
    flipped: flag("landscape"),
    margin: (x: margin, y: margin + 8mm),
    header: context {
      let n = counter(page).get().first()
      // A title block or cover already heads the first page. The default
      // header has nothing to show when there is no title and no date.
      let empty = not has("header") and title == none and date == none
      if header-fmt != "" and (n > 1 or cover) and not empty {
        let vals = (
          page: str(n), pages: str(counter(page).final().first()),
          title: title, author: author, date: date,
        )
        if modern {
          set text(7.5pt, fill: muted, tracking: 1pt)
          upper(band(header-fmt, vals, single: left))
        } else {
          set text(8pt, fill: muted)
          band(header-fmt, vals, single: left)
        }
        v(-6pt)
        line(length: 100%, stroke: 0.4pt + ink.lighten(70%))
      }
    },
    footer: context {
      let n = counter(page).get().first()
      if modern and not has("footer") {
        // A numbered chip in the corner.
        align(right, box(fill: accent, inset: (x: 5pt, y: 3pt), radius: 2pt,
          text(7.5pt, fill: white, weight: "bold", str(n))))
      } else if footer-fmt != "" {
        set text(8pt, fill: muted)
        let vals = (
          page: str(n), pages: str(counter(page).final().first()),
          title: title, author: author, date: date,
        )
        band(footer-fmt, vals, single: center)
      }
    },
  )

  set par(justify: true, leading: if modern { 0.7em } else { 0.65em })
  set heading(numbering: "1.1") if flag("numbered")
  show heading: set text(font: heading-font)
  show heading: set block(above: 1.3em, below: 0.7em)
  show heading: set text(fill: accent) if not modern
  // Modern: a large display heading over a short rule, small capitals for sections.
  show heading.where(level: 1): it => {
    if modern {
      block(above: 1.6em, below: 1em, {
        text(2.1em, weight: "bold", fill: ink, it)
        v(-0.75em)
        line(length: 18mm, stroke: 2.5pt + accent2)
      })
    } else { it }
  }
  show heading.where(level: 2): it => {
    if modern {
      block(above: 1.5em, below: 0.7em,
        text(1.12em, font: body-font, weight: "bold", fill: accent, tracking: 0.6pt, upper(it)))
    } else { it }
  }
  show heading.where(level: 3): set text(font: body-font, fill: ink) if modern
  show link: set text(fill: accent)
  set terms(hanging-indent: 1.5em)
  set list(marker: text(fill: accent2, sym.bullet)) if modern

  // Code: wrap long lines, shade blocks.
  show raw: set text(font: mono-font, size: 0.82em)
  show raw.where(block: true): block.with(fill: if modern { paper } else { luma(245) }, inset: 8pt, radius: 3pt, width: 100%)
  show raw.where(block: false): box.with(fill: if modern { paper } else { luma(240) }, inset: (x: 2pt), outset: (y: 2pt), radius: 2pt)

  // Tables: pandoc wraps them in figures, which must be allowed to break across pages.
  show figure: set block(breakable: true)
  show figure.where(kind: table): set figure.caption(position: top)
  // Diagrams arrive as figures with an empty caption. Show no "Figure 1:" for those.
  show figure.where(kind: image): it => {
    if it.caption == none or it.caption.body in ([], [ ]) { align(center, it.body) } else { it }
  }
  set table(
    stroke: if modern { none } else { (x, y) => (bottom: 0.4pt + luma(180)) },
    inset: if modern { (x: 8pt, y: 6pt) } else { 5pt },
    fill: (x, y) => if modern {
      if y == 0 { ink } else if calc.odd(y) { paper }
    } else if y == 0 {
      if plain { luma(235) } else { accent.lighten(85%) }
    },
  )
  show table: set text(size: if modern { 0.95em } else { 0.82em })
  show table: set par(justify: false)
  show table: set align(left)
  show table.cell.where(y: 0): set text(weight: "bold")
  show table.cell.where(y: 0): set text(fill: white) if modern

  show quote.where(block: true): it => block(
    stroke: (left: 2pt + accent), inset: (left: 10pt, y: 4pt), it.body,
  )
  // Images never exceed the text width.
  show image: it => layout(sz => {
    let natural = measure(it)
    if natural.width > sz.width { block(width: 100%, it) } else { it }
  })

  if title != none and not cover {
    if modern {
      block(below: 1.4em, {
        set par(justify: false)
        if author != none or date != none {
          block(below: 0.9em, text(0.8em, fill: muted, tracking: 1.2pt, weight: "bold",
            upper((author, date).filter(x => x != none).join([ · ]))))
        }
        text(2.6em, weight: "bold", font: heading-font, title)
        if subtitle != none { block(above: 0.9em, text(1.2em, fill: ink.lighten(30%), subtitle)) }
        v(-0.2em)
        line(length: 18mm, stroke: 2.5pt + accent2)
      })
    } else {
      align(center)[
        #text(1.9em, weight: "bold", fill: accent, font: heading-font, title)
        #if subtitle != none { block(above: 0.7em, text(1.15em, fill: muted, subtitle)) }
        #if author != none or date != none {
          v(-0.4em)
          text(1.05em, (author, date).filter(x => x != none).join([ · ]))
        }
      ]
      v(0.8em)
    }
  }

  if flag("toc") {
    outline(depth: 3)
    pagebreak(weak: true)
  }

  body
}
