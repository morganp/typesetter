// PROTOTYPE, hand-written Typst. Not produced by typesetter. Shows what a designed template could look like.
#let ink = rgb("#1d2433")
#let accent = rgb("#5b3fa8")
#let warm = rgb("#e08a2c")
#let paper = rgb("#f5f2ec")
#set document(date: none)
#set text(font: ("Noto Sans", "Noto Sans JP"), size: 9.5pt, fill: ink)
#set par(justify: true, leading: 0.7em)

// ---- cover
#page(margin: 0pt, fill: paper)[
  #place(top + left, rect(width: 100%, height: 46%, fill: accent))
  #place(top + left, dx: 62%, dy: 30%, circle(radius: 4.2cm, fill: warm))
  #place(top + left, dx: 20mm, dy: 22mm, text(9pt, fill: white, tracking: 2pt, weight: "bold")[PLATFORM TEAM · Q4 2026])
  #place(top + left, dx: 20mm, dy: 52%, block(width: 60%)[
    #text(34pt, weight: "bold", font: "Libertinus Serif")[Quarterly \ Engineering Report]
    #v(4mm)
    #text(12pt, fill: ink.lighten(30%))[Delivery, reliability and what comes next]
  ])
  #place(bottom + left, dx: 20mm, dy: -18mm, text(9pt, fill: ink.lighten(40%))[8 December 2026 #h(1em) | #h(1em) Prepared by Example Agent])
]

// ---- body
#set page(margin: (x: 20mm, top: 24mm, bottom: 22mm), fill: white,
  header: [#set text(7.5pt, fill: ink.lighten(45%), tracking: 1pt); QUARTERLY ENGINEERING REPORT #h(1fr) Q4 2026 #v(-5pt) #line(length: 100%, stroke: 0.4pt + ink.lighten(70%))],
  footer: context [#set text(7.5pt, fill: ink.lighten(45%)); #h(1fr) #box(fill: accent, inset: (x: 5pt, y: 3pt), radius: 2pt, text(fill: white, weight: "bold", counter(page).display()))])
#show heading.where(level: 1): it => block(below: 0.9em)[#text(20pt, font: "Libertinus Serif", weight: "bold", it.body) #v(-0.5em) #line(length: 18mm, stroke: 2.5pt + warm)]
#show heading.where(level: 2): it => block(above: 1.3em, below: 0.6em, text(11pt, fill: accent, weight: "bold", upper(it.body), tracking: 0.6pt))
#let card(n, label) = box(width: 1fr, fill: paper, radius: 4pt, inset: 10pt)[#text(22pt, weight: "bold", fill: accent, n) \ #text(8pt, fill: ink.lighten(35%), label)]
#let callout(title, body, c: accent) = block(width: 100%, fill: c.lighten(90%), stroke: (left: 3pt + c), inset: 10pt, radius: (right: 4pt))[#text(weight: "bold", fill: c, title) \ #body]

= Summary
#text(12pt, fill: ink.lighten(15%))[Three services shipped, latency fell by a third, and one project slipped. This page is the short version; detail follows by team.]

#v(2mm)
#grid(columns: 4, gutter: 4mm, card[3][services shipped], card[−34%][p99 latency], card[99.97%][availability], card[1][project slipped])

== Highlights
#columns(2, gutter: 7mm)[
  The ingest service went live on schedule and now carries all production traffic. Search indexing moved to incremental updates, which removed the nightly rebuild window.

  Billing export did not start. It was blocked by the schema review, which is now booked for January.
  #colbreak()
  #callout([Decision needed], [Approve the January schema review slot, or billing export moves to Q2.], c: warm)
  #v(2mm)
  #callout([Note], [Latency numbers are p99 over the final four weeks of the quarter.])
]

#v(3mm)
#block(inset: (left: 14pt), stroke: (left: 1.5pt + warm))[#text(15pt, font: "Libertinus Serif", style: "italic")[“Removing the nightly rebuild gave us back six hours of maintenance window a week.”] \ #text(8pt, fill: ink.lighten(40%))[SEARCH TEAM LEAD]]

== Latency by service
#table(columns: (1fr, auto, auto, auto), align: (left, right, right, right), stroke: none, inset: (x: 8pt, y: 6pt),
  fill: (x, y) => if y == 0 { ink } else if calc.odd(y) { paper },
  table.header(..([Service], [p50 ms], [p99 ms], [Change]).map(c => text(fill: white, weight: "bold", c))),
  [Gateway], [12], [85], text(fill: rgb("#2e8b57"))[−21%], [Ingest], [40], [310], text(fill: rgb("#2e8b57"))[−38%], [Search], [25], [190], text(fill: rgb("#2e8b57"))[−34%], [Billing], [—], [—], text(fill: warm)[not started])

== Pipeline
#figure(image("diagram.svg", width: 55%), caption: [Markdown to PDF, the path every report takes.], supplement: none)
