# Y-Zipper for SolidCraft

**Y-Zipper Direct for SolidCraft** generates three straight rails and a detachable two-part slider without an input 3MF. It builds the wave teeth, ball-and-socket seats, guide grooves, and rotary lock as native SolidCraft solids, based on the paper and Grasshopper definition. [Paper and figures](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [Grasshopper analysis](docs/upstream-analysis.md)

![Generating flat rails and the locking slider through the SolidCraft plugin menu and preview forms](examples/images/direct-workflow.gif)

## Generate directly in SolidCraft

1. Open a successful GitHub Actions run for this branch, download the `y-zipper-review` artifact, and extract `y-zipper-direct-0.4.2.zip`. Install the ZIP in SolidCraft 0.58.0 under **Preferences → Plugins → Install plugin…**. [GitHub Actions builds](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. Open **Plugins → Generate straight rails**. The default makes three 63.58 mm rails with eight teeth each. Choose `flat` for printing or `closed` to see the assembled rod.
3. In a new design, run **Generate locking slider** to make the converger and separator in print orientation. **Running clearance** controls the gap at the guides and rotary lock. It defaults to 0.38 mm.
4. Use **Print chamfer** to adjust the bed-side edges of the teeth, the slider flange undersides, and the converger inlet. The default is 0.30 mm. Choose 0 to 0.50 mm in 0.01 mm increments. Enter 0 to omit the chamfer.
5. Save each design as `.sc` and export it as 3MF for printing.

The flexible bridge prints on the first layer in the flat layout. The converger has open lock tracks, and the separator's pins have tapered shoulders. The straight rails use an 8 mm pitch. Printed fit and interchangeability with the author's parts are unverified. [A1 slice comparison](docs/validation.md#v041-print-oriented-geometry-on-windows) · [Curved and twisted rails roadmap](docs/roadmap.md)

## Build and export test pieces

Use Rust 1.94.1 with the `wasm32-unknown-unknown` target, wasm-tools 1.264.0, PowerShell 7, Node.js, and SolidCraft CLI 0.58.0. Run `pwsh -File scripts/build.ps1` to create `dist/y-zipper-direct-0.4.2.zip`. Export the eight-tooth rails and both slider modules as `.sc` and 3MF with the following command.

```powershell
node scripts/verify-mcp.mjs dist/y-zipper-direct-0.4.2.zip --direct dist/direct-a1-v0.4.2
```

## Generate from the author's 3MF

Use **Y-Zipper Original for SolidCraft** with jiaji3DP's original 3MF to generate the geometry released on MakerWorld. [Source model](https://makerworld.com/models/2658782#profileId-2940552) · [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/)

1. Open a successful GitHub Actions run for this branch, download the `y-zipper-review` artifact and extract `y-zipper-original-0.3.0.zip`. In SolidCraft 0.58.0, install it under **Preferences → Plugins → Install plugin…**. [GitHub Actions builds](https://github.com/SpesTechLLC/y-zipper-design-tool/actions/workflows/plugin.yml?query=branch%3Asolidcraft%2Fupstream-geometry)
2. Download jiaji3DP's 3MF using the designer's print profile. Open **Plugins → Generate from Original Y-Zipper** and select the 3MF. [MakerWorld designer profile](https://makerworld.com/models/2658782#profileId-2940552)
3. Choose `strips` in **Parts**. Leave **Strip length (mm)** blank for the original 224.18 mm, or enter a length. SolidCraft reports the nearest length on the original 3.92 mm pitch. An input of 95 mm produces three 94.82 mm strips.
4. Run the same command with `slider` selected to generate the separator and converger together with their locks. Save each generated design as `.sc`, or export it as 3MF for printing. [MCP and print instructions (Japanese)](docs/original.ja.md)

## Build the importer

Use Rust 1.94.1 with the `wasm32-unknown-unknown` target, wasm-tools 1.264.0, PowerShell 7 and SolidCraft CLI 0.58.0. Run `pwsh -File scripts/build-original.ps1` to build the plugin ZIP. Pass `-Source3mf` with the author's file to also test generation and reopening in SolidCraft. [Build and verification guide (Japanese)](docs/original.ja.md#ビルドと出典)

[日本語](README.ja.md)
