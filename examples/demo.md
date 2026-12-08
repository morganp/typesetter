---
title: Typesetter Demo
author: Rendered by typesetter 0.1.0
date: 2026-12-08
---

# What this shows

This page was written as markdown and rendered with one command. It covers the features an agent is likely to use: **bold**, *italic*, `inline code`, [links](https://typst.app), footnotes[^1] and "smart quotes".

> Markdown from other agents is treated as untrusted. Images outside the
> resource directory are refused and Typst code is never run.

## A table

| Engine | Small doc | Math | Footprint |
|:-------|----------:|:----:|----------:|
| Typst | 0.6 s | Good | 45 MB |
| WeasyPrint | 1.4 s | Poor | 450 MB |
| Headless Chrome | 1.1 s | Good | 755 MB |
| Pandoc + Tectonic | 3.4 s | Best | 340 MB |

## Code

```rust
pub fn render(markdown: &str, resource_dir: Option<&Path>, opts: &Options) -> Result<Rendered> {
    opts.validate()?;
    let ast = pandoc_to_ast(markdown)?; // gfm reader, no raw passthrough
    compile(sanitize(ast, resource_dir)?, opts)
}
```

## Math

The Gaussian integral, inline as $\int_0^\infty e^{-x^2}\,dx$, and displayed:

$$
\int_{0}^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
\qquad
\sum_{k=1}^{n} k = \frac{n(n+1)}{2}
$$

## An image

![Markdown to PDF](diagram.svg)

## Lists

1. Ordered item
   - Nested bullet
   - Another, with unicode: café, Привет, 日本語, 한국어, ✓ 🚀
2. Second item

- [x] Task done
- [ ] Task open

Term
: A definition list entry.

[^1]: Footnotes are set at the foot of the page.
