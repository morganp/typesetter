# Typesetter

PDF generation utility for other agents. An agent sends markdown (or a suggested rendering/layout) and gets a PDF back.

## Status

Built 2026-12-08: Rust CLI, Typst engine, pandoc front end, diagram blocks, bundled fonts, agent skill. Tests pass. Latest tag `v0.5.0` (named styles, `modern` template, layout blocks). MCP server registered with Claude Code at user scope.

- Evidence: `docs/research.md`. Decisions: `docs/decisions.md`. Plan: `todo.md`. Usage: `README.md`.
- Next: the MCP server moves to the PVE host (v0.6, no shared filesystem with callers).
- The "Open decisions" list below is the original brief. `docs/decisions.md` supersedes it.

## Code map

- `src/lib.rs`: `render(markdown, resource_dir, options) -> Rendered`. The pipeline. No CLI or MCP concerns.
- `src/sanitize.rs`: rewrites the pandoc JSON AST. All untrusted-input rules live here.
- `src/diagrams.rs`: fenced diagram blocks (mermaid, dot, wavedrom, fretdrom, drumdrom) rendered by external CLIs. fretdrom (https://github.com/morganp/fretdrom) and drumdrom (https://github.com/morganp/drumdrom) are separate projects; when they are not on PATH, set `TYPESETTER_FRETDROM` and `TYPESETTER_DRUMDROM` to their `bin/cli.js` when testing.
- `src/styles.rs`: named styles (TOML). Built-ins in `assets/styles/`, user styles in `$XDG_CONFIG_HOME/typesetter/styles`. Precedence: option, style, template default.
- Components (`::: lead`, `cards`, `columns`, `callout`, `pullquote`, `pagebreak`) are rewritten in `src/sanitize.rs` into calls to `ts-*` functions in `assets/theme.typ`. Those calls are the only Typst the pipeline writes: escape every attribute with `typst_string`.
- `src/fonts.rs`: bundled font manifest (URLs pinned to commits, SHA-256), install and lookup. Fonts live in `$XDG_DATA_HOME/typesetter/fonts` (`typesetter fonts status` prints the resolved path).
- `src/svg.rs`: rewrites `font-family` inside SVGs to bundled families.
- `skill/SKILL.md`: the agent skill. After editing, copy it to `~/.claude/skills/typesetter/SKILL.md`.
- Installed binary: `~/.local/bin/typesetter` (`cargo install --path . --root ~/.local`). Reinstall after changes or agents keep using the old build.
- `src/options.rs`: `Options`, validation, mapping to `typst --input` values.
- `src/process.rs`: subprocess runner with timeout.
- `src/main.rs`: clap CLI. Thin.
- `src/mcp.rs`: MCP stdio server (`typesetter mcp`), one tool `render_pdf`, built on `rmcp`. Part of the binary, not the library. Never print to stdout there: stdout is the protocol.
- `tests/mcp.rs`: drives the server with raw JSON-RPC.
- `assets/theme.typ`, `assets/template.typ`: compiled into the binary.
- `tests/render.rs`: end to end tests. Need pandoc, typst and poppler on PATH.
- CI: `.github/workflows/ci.yml` builds, lints and tests on Linux with pinned pandoc and typst. Bump the versions there when the README's change.
- Run `cargo test` after any change. Look at rendered pages (`pdftoppm -png -r 50`) after theme changes; tests do not check layout.

## Goals

- Input: markdown, plus optional rendering hints (template, page size, theme, header/footer, fonts).
- Output: a PDF file path (and optionally bytes) returned to the caller.
- Callable by other agents with minimal setup.
- Deterministic: same input gives same PDF.
- Fast and offline. No network calls at render time.

## Open decisions (resolve in research, record answers in `docs/decisions.md`)

1. **Interface**: CLI script, MCP server, or both.
   - Leaning: core library + thin CLI + thin MCP wrapper over the same core, so the choice stays cheap to change.
   - MCP pros: discoverable tool schema, agents call it natively.
   - MCP cons: more moving parts, server lifecycle, file transfer across sandboxes.
   - CLI pros: trivial to test, usable from any agent with Bash.
2. **Render engine**. Candidates to compare on output quality, install weight, speed, table/code/math/image support, page control:
   - Typst (markdown to typst via pandoc or cmark, then compile)
   - Pandoc + LaTeX (tectonic or xelatex)
   - HTML + CSS to PDF (WeasyPrint, headless Chromium, Prince)
   - Rust-native (typst crate, printpdf, genpdf)
   - Python (reportlab, fpdf2)
3. **Language**: Rust, Python, or Node. Weigh against the engine choice and MCP SDK maturity.
4. **Rendering hints schema**: what "suggested renderings" means. Likely a small JSON/YAML options object (template name, page size, margins, theme, title block) plus raw CSS or Typst override as an escape hatch.
5. **Output delivery**: write to a path the caller gives, to a default output dir, or return base64. Decide based on how agents share filesystems.

## Environment notes

- Developed on macOS arm64. CI runs on Linux x86_64.
- Installed via Homebrew on 2026-12-08 for research: typst 0.15.1, pandoc 3.14, tectonic 0.17.0, weasyprint 70.0. Chrome is in /Applications. Note required installs in README.
- `scratch/<engine>/` holds evaluator output: themes, safety probes, scripts. Reuse `scratch/typst/style/` as the starting theme.
- Repository: https://github.com/morganp/typesetter

## Research method

- Build a small fixture set in `fixtures/`: plain prose, headings, tables, code blocks, images, long document, unicode/CJK, math, nested lists.
- Render each fixture with every candidate engine into `scratch/<engine>/`. Compare visually and by time/size.
- Record results in `docs/research.md` as a table. Pick the engine with evidence, not memory.
- Use subagents for independent engine evaluations. Keep raw output out of main context.

## Conventions

- Todos live in `todo.md` at project root. Update in place.
- Tag releases with Semantic Versioning 2.0.0.
- No em dashes in comments or generated text.
- Keep the core library free of CLI or MCP concerns. Wrappers stay thin.
- Tests: golden-file checks on extracted PDF text and page count, not byte equality (PDF metadata varies). Pin the creation date so output stays deterministic.
- Any MCP tool must validate input, cap input size, and never execute embedded code or shell from markdown. Treat markdown from other agents as untrusted (no arbitrary file reads via image paths, no remote fetches unless allowed).

## Layout (planned, adjust after research)

```
CLAUDE.md
todo.md
docs/        research.md, decisions.md
fixtures/    sample markdown inputs
scratch/     engine comparison output (gitignored)
src/         core library, cli, mcp wrapper
```
