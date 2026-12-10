# Validation

## Actual results on Windows

SolidCraft desktop and CLI 0.58.0 ran the v0.1.0 review package. The Rust workspace passed **6 unit tests**. `solidcraft-cli plugin check` accepted the component folder and the distribution ZIP. `solidcraft-cli plugin test plugin/y-zipper --require-cases` passed **15 cases** with zero skips.

The native MCP stdio integration discovered all nine tools and inspected the schema, generated editable solids, checked interference, regenerated with the edit token, rejected a stale token, and verified Undo and Redo. It regenerated an arc and verified rollback when another feature followed a generated sketch. It reopened a saved design, joined an extra feature using a standard CAD command, refused to replace the edited model, and preserved an unrelated box when removing the plugin model. The desktop GUI was used to preview, generate the default 100 mm model, change the section side from 22 mm to 30 mm, Undo once and save `.sc`. The saved GUI design was reloaded and its three closed bodies measured.

| Sample | Closed bodies | Teeth per strip | Total volume (mm³) | MCP generation |
| --- | ---: | ---: | ---: | ---: |
| Straight 100 mm | 3 | 12 | 10,266.198 | 0.61 s |
| Straight 300 mm, side 30 mm | 3 | 37 | 44,779.756 | 2.77 s |
| Arc R150, 90° | 3 | 29 | 25,008.177 | 7.57 s |
| Arc R70, −45° | 3 | 6 | 5,857.525 | 2.08 s |
| Fit coupon | 3 | 4 | 3,280.533 | 0.33 s |
| Clearance comparison | 12 | 4 per variant | 13,190.922 | 1.06 s |
| Bridge comparison | 9 | 4 per variant | 9,841.598 | 0.73 s |
| Flat 420 mm, two plates | 6 | 52 across two plates | 43,071.526 | 3.57 s |

The four zipped assemblies each returned zero volumetric interferences. The host evaluated native solids with its normal kernel checks. Each of the eight STEP files was reimported as closed solids and matched the source’s body count, total volume to 0.001 mm³ and bounding box to 0.005 mm. All 15 STL/3MF exports reimported as meshes. The 14 binary STLs passed the edge-manifold and orientation check after welding at 0.0001 mm. Coupon and split meshes fit within the 256 mm test build envelope. Timing is a single local MCP sample, including host work. The Wasm guest’s 5-second deadline excludes time spent inside native CAD commands.

## Reproduce

```powershell
pwsh -File scripts/build.ps1
node scripts/verify-mcp.mjs dist/y-zipper-0.1.0.zip dist/new-samples
node scripts/verify-exports.mjs dist/new-samples
solidcraft-cli snapshot dist/new-samples/straight-100.sc --out dist/new-samples/straight-100.png --no-grid --no-axes
```

Use a new output folder for each run. `verification.json` contains generation inputs, model IDs, timings, and full CAD measurements. `roundtrip.json` contains export verification. The repository includes native sample designs and snapshots. The review release also includes a ZIP with STEP, STL and 3MF examples.

## Open validation

There was no Rhino solver comparison or physical printing. The GH file and embedded scripts were examined with GH_IO and compared with the public paper. Arc unfolding, strain and fatigue, a working guide/slider and cut-end connectors remain experimental work. Mesh reimport checks file readability and bounds. Mechanical fit and the slicer's toolpaths require a physical coupon test.
