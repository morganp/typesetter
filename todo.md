# Todo

Plan follows `docs/decisions.md` (proposed 2026-12-08, awaiting confirmation).

## Research (done)
- [x] Build fixture markdown set in `fixtures/`
- [x] Install and trial candidate engines (typst, pandoc+tectonic, weasyprint, headless chromium)
- [x] Compare engines; write `docs/research.md`
- [x] Research interface options (CLI, skill, MCP)
- [x] Propose engine, language, interface, hints schema in `docs/decisions.md`

## Decided
- [x] Rust and Typst (user, 2026-12-08)
- [x] MCP server to move to the PVE host after local checks (see D9 in `docs/decisions.md`)
- [x] Font bundle scope: CJK bundled, downloaded on install, not in the repository

## v0.1.0: CLI renders markdown to PDF (tagged)
- [x] `git init`, `.gitignore`, cargo project
- [x] Core: options, job temp root, pandoc (gfm reader) to AST, sanitise, AST to Typst, `typst compile`
- [x] Themes `report` and `plain` (breakable tables, fallback fonts, code wrap)
- [x] Options: page size, landscape, margins, fonts, accent, toc, numbering, title block, header/footer
- [x] CLI `typesetter render`, JSON result `{path, pages, bytes, warnings}`
- [x] Images: allowlist copy into job root, placeholder and warning on missing, outside or remote
- [x] Input size cap and subprocess timeout
- [x] Tests on the five fixtures: page count, extracted text, identical bytes across two runs
- [x] Safety test: path escape, symlink, remote image, raw Typst, raw HTML
- [x] README
- [x] Commit and tag `v0.1.0`
- [ ] `cargo install --path .`

## v0.2.0: diagram blocks (tagged)
- [x] Diagram blocks: mermaid, dot, wavedrom, fretdrom, drumdrom
- [x] `examples/` with demo and diagram documents

## v0.3.0: usable by other agents (tagged)
- [x] Bundled fonts: `typesetter fonts install`, `--ignore-system-fonts` by default, `--system-fonts` to opt out
- [x] SVG font names rewritten to bundled families
- [x] Skill in `skill/SKILL.md`, installed to `~/.claude/skills/typesetter/`
- [x] Binary installed to `~/.local/bin`
- [ ] Put `fretdrom` and `drumdrom` on PATH (`npm link` in each repo) or set the `TYPESETTER_*` variables where agents run
- [ ] Per-block diagram options (drumdrom style, skins, width)
- [ ] Render diagrams in parallel; Mermaid costs about 2 s each
- [ ] Themes: `article`, `memo`; trusted `--template-file`
- [x] Skill tested by a fresh agent on rough notes: found and used it, one page PDF, no warnings
- [ ] Task list items show a bullet and a checkbox; drop the bullet
- [ ] Skill description competes with the built-in `pdf` skill, which the test agent loaded first
- [ ] Report missing glyphs as warnings
- [ ] Better column widths for wide tables
- [ ] Vendored `mitex` package if pandoc math output falls short
- [ ] Rerun timings on a quiet machine; update `docs/research.md`

## v0.4.0: MCP (tagged)
- [x] `typesetter mcp` stdio server, one tool `render_pdf`
- [x] Protocol tests in `tests/mcp.rs`
- [x] Called from a headless Claude Code client with `--mcp-config`: tool found, PDF rendered, JSON result read back
- [x] Registered at user scope (`claude mcp add --scope user`, see README)
- [ ] Decide whether skill and MCP server should both be active; they overlap

## v0.6.0: MCP on the PVE host
- [ ] HTTP transport and auth (rmcp streamable HTTP)
- [ ] Hosted tool variant without path arguments
- [ ] Inline markdown in, PDF bytes or URL out (no shared filesystem)
- [ ] Decide how callers supply images
- [ ] Linux build, container or VM with pandoc, typst and bundled fonts
- [ ] Diagram tools on the host: graphviz, node, wavedrom-cli, fretdrom, drumdrom, and mmdc with a headless Chrome

## v0.5.0: styled documents (tagged)
- [x] Direction: Typst only. Designed template, markdown components, named styles (D12)
- [x] `modern` template: display headings, dark table headers, page number chip, full page cover
- [x] Components from fenced divs: lead, cards, columns, callout (and GitHub alerts), pullquote, pagebreak
- [x] Cover page from front matter (`cover`, `subtitle`, `cover-image`)
- [x] Styles: TOML files selected by name, six built in, user directory, `typesetter styles list|show`
- [x] Design fonts in the bundled set: Inter, Source Serif 4, Fraunces, IBM Plex Sans, Space Grotesk, JetBrains Mono, DM Serif Display
- [x] Design guidance in the skill: which style, which block, when to use a cover
- [x] Task lists no longer show a bullet beside the checkbox
- [x] Commit and tag `v0.5.0`
- [ ] `--preview` contact sheet PNG so an agent can review layout in one image
- [ ] Optional AI design pass (`typesetter design in.md -o out.md`): Claude restructures plain text into markdown with components. Separate step so render stays fast. Needed mainly for hosted, non-agent callers
- [ ] Style from an art skill aesthetic file (palette to TOML), so documents and generated images share a brand
- [ ] More components as needs appear: timeline, stat table, sidebar

## Later
- [ ] Spike: comrak to Typst markup, embedded `typst` crate, drop pandoc

- [ ] WeasyPrint as second engine, only if CSS overrides are needed

## Housekeeping
- [ ] `scratch/` holds evaluator output, including a Python venv and `node_modules`; delete once themes and probes are copied out
- [ ] Uninstall unused Homebrew packages if the engine choice stands: `tectonic`, `weasyprint`
