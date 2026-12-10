# Roadmap

## TODO · Curved and twisted Y-Zippers

- Add the paper's **bend**, **coil** and **screw** primitives alongside the straight rod. Expose bend radius and angle, coil radius and turns, and screw pitch and twist. Accept joined SolidCraft sketch curves and edges for custom paths.
- Use arc-length stations and a continuously transported cross-section frame. Apply explicit twist around the path tangent and place each tooth's three seats in the same local frame. Check phase at segment transitions, inner-side spacing in tight bends, and collisions between teeth and the slider.
- Generate the three printable flat rails from the curved or twisted closed geometry. Preserve the tooth sequence and bridge lengths during unfolding. Verify minimum bend radius and twist rate, and add staggered splits for rails that exceed the print bed.

## Further validation

- Solve the upstream Grasshopper graph in Rhino 8 for a dimension-by-dimension comparison. Print a small rail and slider set on the A1 to measure engagement, retention and repeated operation.
- Develop and verify the paper's positive-retention and branch joints.
- Run the same package suite on Linux and macOS.
