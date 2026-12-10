# Working on Y-Zipper for SolidCraft

- Preserve the upstream Git history, `Y-zippers.gh`, original PNGs and MIT notice. The fork remote is `origin`. Do not push changes to `upstream`.
- Shared geometry and validators live in `crates/yzipper-core`. Keep CAD or UI dependencies in the SolidCraft adapter. The manifest, design schema and defaults must agree.
- The supported host for this release is SolidCraft 0.58.0 and `craft:plugin@0.2.0`. Check the actual command schema before changing host calls. The guest targets `wasm32-unknown-unknown`.
- Run `pwsh -File scripts/build.ps1` before submitting changes. Use an isolated SolidCraft session for integration work. Verify body counts and topology after generation and after export/import.
- When operating the plugin, discover it via MCP `tools/list` or `plugin.tools`, then use `validate` before `generate`. Inspect the returned model ID. For a guarded replacement, use `inspect.design_token` with the host’s `expected_design` parameter. Do downstream edits only after the design dimensions are accepted. See [the MCP workflow](docs/ai-usage.md).
- Mark physical suitability and upstream parity as unverified until there is corresponding evidence. Keep the initial release in draft while those checks are open.
- Use FilmCraft in headless mode only.
