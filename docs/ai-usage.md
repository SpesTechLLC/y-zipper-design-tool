# Use from a SolidCraft-connected agent

1. Open a new design or inspect the design the user identified. Start the native server with `solidcraft-cli mcp` for a desktop bridge, or `solidcraft-cli mcp --headless` for a new headless session.
2. Discover the installed entries using MCP `tools/list`. A wrapper exposing just the stock tool set can call `plugin.tools` through `call_command` and invoke `plugin.run` with the installed folder and reviewed package hash.
3. Read `y-zipper.describe` and `y-zipper.list-presets`. Convert natural language to the declared typed fields. Use `validate` without changing the design and inspect the resolved length, pitch, tooth count and warnings. `generate` returns the stable model ID, native body names and measurements.
4. Save the design with SolidCraft’s `file.save` to an explicit new `.sc` path. After reopening it, use `list-models` and `inspect`. Pass the token from `inspect.design_token` as `expected_design` on wrapped regeneration to refuse changes against an old revision.
5. Do extra machining through SolidCraft’s ordinary commands using the returned body names. Make edits after the dimensions are agreed. `regenerate` protects bodies with downstream edits. Save and export through the regular host commands.

Direct MCP calls use the entry field names. The guarded command goes through `call_command` with `id: "y-zipper.regenerate"` and a wrapper holding `approval`, `expected_design` and `params`. The native plugin token is opaque and specific to the open document. Get a fresh value after editing or reopening. [MCP command reference](mcp-reference.md) · [Prompt examples](../examples/prompts.md) · [SolidCraft native MCP guide](https://docs.solidcraft.io/guide/mcp.html)
