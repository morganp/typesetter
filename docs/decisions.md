# Decisions

Date: 2026-12-08. Evidence is in `research.md`.

Status: D1 (Typst) and D3 (Rust) confirmed by the user on 2026-12-08. v0.1 is built on D2, D5, D6, D7 as written, with the changes noted under "As built in v0.1". The rest is still proposed.

## D1. Engine: Typst

Typst is the only candidate that is fast as a one-shot process, small, has real math, and can be locked down with flags that were verified to work.

- WeasyPrint is the runner-up. It wins on CSS overrides, but it is 3x or more slower, has no usable math without a workaround, and carries 450 MB of native dependencies.
- Headless Chrome is rejected: fast only as a warm server, largest footprint, largest attack surface, no page-foot footnotes or TOC page numbers.
- Pandoc + Tectonic is rejected: slowest, silent glyph loss, and file access could not be blocked without an OS sandbox.

Consequence: callers cannot pass raw CSS. Styling goes through structured options (D5).

## D2. Markdown front end: pandoc first, native later

- v0.1 uses the verified route: `pandoc -f gfm+tex_math_dollars+definition_lists+yaml_metadata_block -t typst --columns=10000`, then a separate `typst compile`. Never `--pdf-engine=typst`, which fetched remote images.
- The front end sits behind an interface so it can be replaced.
- Later option: a native Rust parser (comrak) emitting Typst markup, with the `typst` crate embedded. That gives one binary with no pandoc and no raw passthrough by construction. It is untested, so it is a spike, not a commitment.

## D3. Language: Rust

- One installed binary (`cargo install --path .`) that any agent can call. No virtualenv or `node_modules` to manage. Python packaging tools (uv, pipx) are not installed on this machine.
- It is the only language that can embed Typst directly later (D2).
- The Rust MCP SDK is Tier 1.
- Cost: slower to write than Python for what is, in v0.1, a subprocess orchestrator.

## D4. Interface: CLI core, then skill, then stdio MCP

1. CLI: `typesetter render <input.md> -o <out.pdf> [options]`. Markdown in by path (or stdin), PDF out by path, JSON result on stdout.
2. Personal skill in `~/.claude/skills/typesetter/` that tells agents how to call the CLI. Reaches every Claude Code project and subagent on this machine.
3. Stdio MCP server (`typesetter mcp`) over the same core, registered at user scope. One tool, `render_pdf`, taking a markdown path or inline text plus options and returning the PDF path.
4. Remote HTTPS MCP server only if claude.ai or cloud callers are needed. Out of scope for now.

## D5. Rendering hints: structured options, no raw passthrough

Options object (CLI flags, or a JSON file, or MCP tool arguments):

- `template`: named theme (`report`, `article`, `memo`, `plain`).
- `page`: `a4` or `letter`; `landscape`; `margin`.
- `font`, `mono_font`, `font_size`, `accent` colour.
- `title`, `author`, `date`: override front matter.
- `toc`, `numbered_headings`.
- `header`, `footer`: text with `{page}`, `{pages}`, `{title}`, `{date}` placeholders.

Raw Typst from callers is not accepted: it can read any file in the job root and import packages. A trusted `--template-file` flag can exist on the CLI for the user's own themes.

## D6. Output delivery: path on the shared filesystem

- The caller names the output path, or the tool writes to `~/Documents/typesetter/<date>-<slug>.pdf` and returns that path.
- JSON result: `{path, pages, bytes, warnings}`. Warnings include missing images and missing glyphs.

## D7. Safety rules

- Each job compiles in a fresh temporary root. Only the markdown and its allowlisted images are copied in, with realpath checks.
- gfm reader, so raw Typst and raw TeX blocks are not executed.
- Remote images are refused by default. A missing or refused image becomes a placeholder and a warning, not a failed render.
- Typst packages come only from a vendored cache.
- Limits: input size cap and a compile timeout.

## D8. Determinism and fonts

- Pin the creation timestamp (`SOURCE_DATE_EPOCH`, defaulting to 0 unless a date is given).
- Bundle a font set with an explicit fallback list (Latin, CJK, symbols, emoji) and pass `--ignore-system-fonts`, so output matches across machines. Font choice and size budget are open.

## D9. MCP server will move to the PVE host

Stated by the user on 2026-12-08: the MCP server is checked locally first, then moved to the Proxmox (PVE) host.

Consequences for the design:

- The server and its callers will not share a filesystem. Path in, path out only works locally. The hosted server must take markdown inline and return the PDF as bytes, a resource, or a fetchable URL. The core already works on strings and bytes (`render(&str, Option<&Path>, &Options) -> Rendered`), so only the wrapper changes.
- Images: callers cannot point at local files. Options are inline data URIs, an upload step, or an allowlisted fetch. Undecided.
- Transport becomes HTTP rather than stdio, with authentication.
- The host is Linux. Fonts must be bundled (D8) before the move, or output will differ from macOS. The non-macOS fallback list currently names Noto fonts that must be installed there.
- pandoc and typst must be installed in the container or VM.

## As built in v0.1

- D6: no default output directory. Output defaults to the input path with a `.pdf` extension; `-o` is required with stdin.
- D5: templates are `report` and `plain`. No `--template-file` yet.
- D7: raw HTML keeps its text (tags stripped) rather than being dropped whole, with a warning. `<br>` becomes a line break.
- D8: determinism comes from omitting the PDF creation date (`set document(date: none)`), not a pinned timestamp.
- D8, fonts (v0.3): a fixed set of Noto fonts, downloaded once by `typesetter fonts install` into the XDG data directory and verified by SHA-256. Not in the repository or the binary: 42 MB is too much for either. CJK is bundled (JP, KR, SC, regular and bold) rather than left to the system. Renders pass `--ignore-system-fonts` unless `--system-fonts` is given. Font names inside SVG are rewritten to the bundled families, because Typst does not map `sans-serif` or `Helvetica` to anything when system fonts are off.
- Pandoc runs twice (markdown to JSON AST, AST to Typst) so that Rust can sanitise the AST in between.

## D10. Diagram blocks through external tools

Requested by the user on 2026-12-08: mermaid, dot, wavedrom, fretdrom and drumdrom.

- Fenced code blocks in those languages are rendered to SVG by each project's own CLI, then embedded as images. No renderer is reimplemented here.
- Tools are optional. A missing tool or a failed diagram leaves the code block in place with a warning.
- Mermaid output is SVG with HTML labels off and fixed seeds. PDF output from `mmdc` was tried first and dropped: it carries a timestamp, so documents were no longer byte-identical.
- Graphviz restricted mode (`SERVER_NAME`, `GV_FILE_PATH`) is not usable: Graphviz 16 exits when `GV_FILE_PATH` is set. File references are caught by refusing SVG output that contains `<image>`.
- Cost: Mermaid needs node and a headless Chrome. That is the dependency this project rejected as its main engine, now present as an optional extra. It goes to the PVE host only if Mermaid is wanted there.

## D11. MCP server built on the official Rust SDK

Built 2026-12-08 as `typesetter mcp`.

- SDK: `rmcp` 3.12, stdio transport. Chosen over a hand-written JSON-RPC loop because the PVE move (D9) needs streamable HTTP and auth, which the SDK has.
- One tool, `render_pdf`. Arguments mirror the CLI. Markdown comes by absolute path or inline.
- The result is JSON text plus the same object as structured content. No PDF bytes and no resource link: Claude Code was verified to pass the JSON through and read `path`.
- Failures are tool results with `isError`, not protocol errors, so the model can read the reason and retry.
- The MCP code is in the binary (`src/mcp.rs`), not the library. The core still knows nothing about MCP.
- Cost: tokio and the SDK roughly double the dependency count. The CLI path does not start a runtime.
- Not for network exposure as built: path arguments let a caller read any markdown file and write anywhere the user can. D9 needs a wrapper without path arguments.

## D12. Design: named styles and markdown components, Typst only

Asked for: beautiful layouts, good colour and font choices, defined once and reused. Fast render. Plain documents in, something good looking out.

- **One engine.** No second HTML/CSS engine. Design quality comes from a designed Typst template (`modern`), not from caller CSS. Keeps D5: callers send data, never code.
- **Styles are the unit of reuse.** A style is a TOML file: template, four colours (ink, accent, accent2, paper), three fonts (body, heading, mono), page and layout defaults. Unknown keys are rejected. Six are built in. A user's own live in `$XDG_CONFIG_HOME/typesetter/styles` and are picked up by file name.
- **Precedence:** explicit option, then style, then template default. The caller's style beats one named in the document.
- **Documents can name a style, not a file.** `style:` in front matter is checked as a bare name. A bad name is a warning, not an error. `--style path.toml` is a caller-only route.
- **Components are fenced divs.** `::: lead`, `::: cards`, `:::: columns`, `::: callout`, `::: pullquote`, `::: pagebreak`, plus GitHub alerts. The sanitiser turns each into a call to a theme function. These calls are the only Typst the pipeline writes itself; attribute text goes in as an escaped string literal. Tested with injection probes.
- **Fonts:** seven open licence families added as variable fonts from a pinned google/fonts commit. Typst 0.15 reads variable fonts.
- **Speed:** styles and components add no subprocess. A three page styled report renders in about 0.3 s here.
- **AI is not in the render path.** The calling agent is already a model and the skill tells it how to structure content. A built-in Claude call, if added, is a separate optional command that outputs markdown, so the fast path stays fast and deterministic.

## Open questions

1. Hosting details for D9: transport, auth, how PDFs get back to the caller.
