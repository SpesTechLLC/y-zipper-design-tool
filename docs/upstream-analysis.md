# Upstream analysis

The starting point is `Imran2205/y-zipper-design-tool`, local upstream checkpoint `67f1fd3`. The original MIT notice, PNGs and `Y-zippers.gh` remain in the checkout. The analysis used the official GH_IO reader to convert the 475,267-byte archive to GHX, decode its 18 script chunks and open all seven distinct top-level cluster documents. Rhino and Grasshopper were unavailable for executing the definition. Object numbers below are Grasshopper archive indexes, which depend on the upstream revision.

| Area | Evidence from the archive and paper |
| --- | --- |
| Tooth construction | Top-level objects 621–623 share a tooth-generation cluster. Its sketch, loft, extrusion, solid union, solid difference and variable edge fillet depend on left/right points, `step_x`, `step_y`, `curve_shape`, `zipper_gap`, `gap_conpensation` and `additional_zipper_width`. Stored cluster panels include 4, 8, 0.2, 1.1, 6 and 0.3. These are graph inputs at different stages, so they cannot all be interpreted as physical dimensions or clearances by reading their values alone. |
| Three directions | The paper's Fig. 3 shows three cyclic sets of matching teeth, bridges, guide rails and ball nodes/sockets. The ball/socket interface resists shear. The article attributes the compression path to the rigid tooth bodies and tension to the bridges. |
| Bridges | The tooth cluster exposes `bridges_inside`, `bridges_outside`, `bridges_n` and `bridges_p`. The paper describes compliant TPU, stiffer PLA, articulated and fabric-integrated bridges as different constructions. |
| Curve input and tooth placement | The top-level graph uses Divide Curve, Evaluate Curve, Plane 3Pt and Orient. Object 502 trims ranges by arc length and object 417 aligns segments to their three source curves. Object 289 creates a 3D spiral. The paper documents straight, bend, coil and screw primitives and sequential continuation. |
| Unfolding and splitting | The graph includes Unroll Brep. Object 506 matches source and developed edges by length. Object 546 orients paired long and short edges. The paper describes recursive unfolding, interlocking joints and staggered cuts on the three strips. |
| UI | HumanUI window creation, button controls, sliders and value listeners are separate graph objects from Loft, Sweep1, Unroll Brep and boolean features. The Python scripts include Rhino baking, button state and geometry handling. |
| Constraints | The cluster has numeric sliders and Boolean branches. Identifying operating dimensions and tolerances from a solved Grasshopper model remains open. GH_IO exposed the archive structure and source, with no solver execution. |

## Direct generation in SolidCraft

Y-Zipper Direct uses cluster 621–623's placement of a repeated tooth between two offset seats, its stepped profile construction, the archived 0.48 mm zipper gap, and the three rail frames. The SolidCraft version uses a cubic profile with tangent seats, an integral flexible bridge, a guide groove on the back, and spherical features. Figure 3 and section 3.1 supply the cyclic arrangement and the 2.4 mm ball and 3.0 mm socket diameters. The nominal 8 mm pitch, other cross-section dimensions, and the profile control points are SolidCraft reconstruction values. Rhino solver output is unavailable for a dimensioned comparison.

Figure 4 supplies the two-part slider architecture. The separator has a spreading ramp and three rail outlets. The converger has a narrowing passage with a key for each rail's guide groove. Three pins engage the curved tracks in the converger flange. The ramp, bayonet dimensions and running clearance are reconstructed from the mechanism. Physical fit and interchangeability with the author's MakerWorld parts require print tests.

In v0.4.1, two shallow guide grooves flank the continuous first-layer bridge. The slider has matching guide keys. The converger's open head tracks and the separator's tapered pin shoulders reduce overhangs in the print layout.

## Earlier SolidCraft design

The first implementation uses three flat faces at 120 degrees and an alternating pair of chamfered lobes on each tooth. The recessed edge clears the adjacent tongue analytically for straight sections. A narrower continuous bridge connects the teeth. The flat version preserves the SolidCraft tooth profiles and flips the plate over its long axis onto the print bed. The split layout cuts only between whole pitches. The tooth, bridge, guide and split interfaces differ from the upstream mechanism. Physical fit, stiffness, slider compatibility and matching upstream dimensions remain unverified.

For the host, SolidCraft desktop and CLI both report 0.58.0. The tagged source provides `craft:plugin@0.2.0`. The guest is a component built from `wasm32-unknown-unknown` with no WASI. The actual CLI confirmed `plugin check` and `plugin test --require-cases` on a minimal read entry. The GUI is manifest-defined and the same entries are advertised by the native MCP server.

References: [upstream repository](https://github.com/Imran2205/y-zipper-design-tool), [MIT project and figures](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html), [CHI 2026 paper](https://doi.org/10.1145/3772318.3790723), [official plugin guide](https://docs.solidcraft.io/dev/plugins.html), [official MCP guide](https://docs.solidcraft.io/guide/mcp.html), [plugin template](https://github.com/AlpDmr/solidcraft-plugin-template), [Gridfinity plugin](https://github.com/tharje/gridfinity-solidcraft).
