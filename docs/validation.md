# Validation

## v0.4.2 print chamfers on Windows

SolidCraft tested the rail chamfer at 0, 0.01, 0.30 and 0.50 mm, and the slider at 0.01, 0.30 and 0.50 mm. The direct MCP tests check that a tooth tip clears a probe at first-layer height and contacts it above the bevel, that the flexible bridge still reaches the first layer, and that the guides and rotary lock still fit in CAD. The default print samples had no timeline warnings and reimported as three closed rail meshes and two closed slider meshes.

Bambu Studio sliced the two default 0.30 mm chamfer plates without warnings using the A1 0.4 mm nozzle and 0.20 mm Standard profiles. The TPU rail plate reported 32 s of bridge toolpaths and the PLA slider plate reported 209 s. Printed fit and first-layer appearance remain unverified.

## v0.4.1 print-oriented geometry on Windows

The direct MCP test checks for material between teeth at first-layer height, three closed rail bodies in both layouts, the swept slider passages, and the insertion, rotation and axial capture of the lock. The 3MF round trips produced three closed rail meshes and two closed slider meshes.

Both revisions were sliced in Bambu Studio using the A1 0.4 mm nozzle and 0.20 mm Standard profiles. The 63.58 mm rails used the same TPU profile, and both slider modules used the same PLA profile.

| Test plate | Estimated bridge toolpath time, v0.4.0 | Estimated bridge toolpath time, v0.4.1 |
| --- | ---: | ---: |
| Three rails, 63.58 mm each | 105 s | 32 s |
| Separator and converger | 237 s | 209 s |

Bambu Studio reported no slice warnings for either v0.4.1 plate. As a reference, the imported 94.82 mm MakerWorld strips had no reported bridge toolpaths, and the two MakerWorld slider modules totalled 67 s on separate plates. Their dimensions and architecture differ from the direct model. These times are slicer estimates. Physical fit and print quality remain unverified.

## v0.4.0 direct generation on Windows

SolidCraft CLI 0.58.0 validated the package and ran its plugin cases. The native MCP test checked three closed solids in both rail layouts and two closed solids for the slider. It checked the three pairs of interlocked rails and used swept rail envelopes to check six passage pairs. Sampled insertion and rotation positions produced no volumetric interference. In the locked position, lifting the separator 0.8 mm produced interference at the mechanical capture.

The 63.58 mm flat rails and both slider modules were exported as 3MF, reimported as closed meshes, and sliced successfully with the A1 0.4 mm nozzle and 0.20 mm Standard profile in Bambu Studio. The rail test used a TPU profile and the slider used a PLA profile. Physical printing, operation force, and compatibility with the MakerWorld model remain open.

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

## v0.2.0 fittings

The Windows SolidCraft 0.58.0 run passed 9 Rust tests and 19 plugin cases with no skips. The package and its ZIP passed plugin check. The native MCP test discovered 12 tools and opened an actual v0.1.0 design. It verified the upgrade to storage format 2 on edit, persistence of both fitting records, safe removal, and Undo.

For the slider, the test lofted a conservative full-depth strip envelope through each of the three passages and checked all three against the actual guide solid. The joint was oriented along the zipper axis and tested against two native 32 mm assembled rods, with three strips on each side. No volumetric intersections or unchecked pairs were reported for either fitting.

The fitting examples reloaded as four STEP designs and six STL/3MF files. The print kits fit within 256 × 256 × 256 mm. The 3MF bytes were identical before and after the storage-format-only rebuild. Bambu Studio 2.9.1 sliced both 3MF plates using its A1 0.4 mm, 0.20 mm Standard and Generic PLA profiles, with supports disabled and no slicer warnings. The slider kit was estimated at 87 min 53 s and 30.0 g. The joint kit was estimated at 56 min 4 s and 10.3 g. No physical printing, cycle testing or axial load testing was performed.
