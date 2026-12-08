---
title: Diagram Blocks
date: 2026-12-08
---

Fenced code blocks in these languages are drawn as diagrams.

## Mermaid

```mermaid
flowchart LR
  A[Agent] -->|markdown| B(typesetter)
  B --> C{diagrams?}
  C -->|yes| D[render tools]
  C -->|no| E[Typst]
  D --> E --> F[(PDF)]
```

## Graphviz dot

```dot
digraph { rankdir=LR; node [shape=box, fontname="Helvetica"];
  Markdown -> AST -> Typst -> PDF; AST -> Diagrams -> Typst; }
```

## WaveDrom

```wavedrom
{ signal: [
  { name: "clk",  wave: "p......." },
  { name: "req",  wave: "0.1..0.." },
  { name: "ack",  wave: "0...1.0." },
  { name: "data", wave: "x.3..x..", data: ["D0"] }
]}
```

## Fretdrom

```fretdrom
{ chord: { name: "C Major", frets: "x32010", fingers: "-32-1-" } }
```

## Drumdrom

```drumdrom
{
  format: 'drumdrom', version: 1, name: 'Rock backbeat',
  tempo: 100, time: [4, 4], steps_per_beat: 4,
  lanes: [
    { id: 'hh', wave: 'x.x.x.x.x.x.x.x.' },
    { id: 'sd', wave: '....x.......x...' },
    { id: 'bd', wave: 'x.......x.......' }
  ]
}
```

## A broken diagram stays as code

```dot
digraph { a -> 
```
