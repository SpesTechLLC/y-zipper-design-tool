# Changelog

## v0.4.2 · Adjustable print chamfers

- Added a 0–0.50 mm print chamfer to the underside of each tooth and the slider's flange edges and converger inlet. The default is 0.30 mm.
- Verified the relieved tooth edge, first-layer bridge, guide passages and lock capture in SolidCraft.

## v0.4.1 · Print-oriented geometry

- Moved the flexible rail bridge down to the first layer and cut two shallow, sloped grooves alongside it.
- Matched the separator and converger guides to the new grooves, opened the head tracks on the converger, and tapered the pin shoulders on the separator.
- Replaced the rendered README animation with the actual SolidCraft generation workflow.

## v0.4.0 · Direct generation review build

- Added source-free generation of three straight rails with wave teeth, spherical seats, flexible bridges and guide grooves.
- Added a detachable separator and converger with a three-pin rotary lock.
- Checked closed rail and slider clearance in SolidCraft, reopened both print 3MFs, and sliced the test parts for the Bambu Lab A1.
- Added roadmap items for bends, coils, screws and custom sketch paths.

## v0.2.0 · Review build

- Added a straight tapered slider with three entrances and a double-ended triangular slip-fit connector.
- Added GUI and MCP fitting validation, generation and persistence. Existing v0.1 designs can be opened.
- Verified the slider passage and joint clearance in SolidCraft and sliced both A1 trial plates in Bambu Studio.

## v0.1.0 · Review draft

- Added native straight and circular-arc assemblies and straight flat build plates.
- Added fit, clearance and bridge-thickness coupons, and plain-end splitting at whole pitches.
- Added GUI forms and nine native MCP entries. Stored parameters and stable IDs in the SolidCraft document.
- Added guarded regeneration, rollback, one-step Undo and native CAD export examples.
- Added SolidCraft CLI package checks, integration tests, a real MCP lifecycle test and Windows CI.
