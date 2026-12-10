# Y-Zipper for SolidCraft

**Y-Zipper Original for SolidCraft** builds straight strips and the two-module slider directly from the author's MakerWorld 3MF. Select the strip length to repeat the original 3.92 mm pitch. The importer works from the SolidCraft menu and through `file.import` in MCP. [Original geometry guide (Japanese)](docs/original.ja.md)

Design three-sided zipper strips, tapered sliders and straight joints in SolidCraft 0.58.0. The same Rust/WASM plugin runs from the Model ribbon, the CLI and SolidCraft’s native MCP server.

![100 mm assembled Y-Zipper, rendered from its SolidCraft model](examples/images/straight-100.png)

## Install and make a model

1. Get `y-zipper-0.2.0.zip` from the review materials. In SolidCraft, open **Preferences → Plugins → Install plugin…** and select the ZIP.
2. Open a new design. In **Model → Plugins**, choose **Generate Y-Zipper**. The default is a 100 mm straight assembly. Select `flat` for a straight, laid-out set or `arc` for a curved assembled model. **Validate Design** returns the resolved pitch, tooth count and plate layout.
3. Save as `.sc` to keep the model ID and settings. Use **Regenerate Model** with that ID to change dimensions. Use SolidCraft’s **Export** command for STEP, STL or 3MF.

For the first print, use **Generate Fit Coupons → fit**. See the [user guide](docs/user-guide.md) for the starting settings and export workflow. The v0.1.0 tooth profile is experimental. CAD tests cover geometry and interferences. Fit, stiffness and durability still need physical tests.

In v0.2.0, use **Generate Slider** or **Generate Joint** with the ID of a straight model or enter its section dimensions. The sample directory contains editable fittings and a reproducible A1 kit workflow. [Fitting and print guide](docs/fittings.ja.md) · [Native fitting examples](examples/fittings/README.md)

## Use with Codex or another MCP client

Connect to SolidCraft’s native MCP server and look for `y-zipper.generate` and `y-zipper.validate`. A starting prompt is “Validate a 300 mm straight Y-Zipper with a 30 mm section, generate the zipped model and report its ID and measured bodies.” See the [AI workflow](docs/ai-usage.md), [MCP reference](docs/mcp-reference.md) and [more prompts](examples/prompts.md).

## Build and review

Use Rust 1.94.1, the `wasm32-unknown-unknown` target, wasm-tools 1.264.0, PowerShell 7, Node.js 22+, and SolidCraft CLI 0.58.0. Run `pwsh -File scripts/build.ps1`. The script tests the workspace, builds the component, checks and tests the plugin on SolidCraft, packages it, and runs the MCP lifecycle. For reproducible sample models and measurements, see [validation](docs/validation.md).

The original Grasshopper definition, images and MIT license are kept in the repository. The [upstream analysis](docs/upstream-analysis.md) records the inspected GH objects and the changes in this implementation. For the original Rhino workflow, draw a curve in Rhino 8, reference it through `Y-zippers.gh` in Grasshopper, with HumanUI installed, and export the result from Rhino.

[日本語](README.ja.md) · [Architecture](docs/architecture.md) · [Roadmap](docs/roadmap.md) · [License notes](docs/license-notes.md)
