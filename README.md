# Y-Zipper Design Tool

A Grasshopper definition for Rhino 8 that generates Y-Zipper models from user-drawn curves.

## Overview

Y-Zipper Design Tool takes a single input curve and produces a Y-Zipper model in Rhino. The resulting geometry can be exported from Rhino as STL or 3MF for fabrication workflows, or as STEP for CAD exchange.

## Requirements

- **Rhino 8**
- **Grasshopper** (bundled with Rhino 8)
- **HumanUI** — required for the current interface. Install it via Rhino's Package Manager. Its macOS compatibility for this workflow is unverified, so Windows is the safer environment.

## Getting Started

1. Open **Rhino 8**.
2. Open `Y-zippers.gh` in Grasshopper.
3. Draw a curve in the Rhino viewport.
4. Reference the curve into the Grasshopper input.
5. The definition generates the Y-Zipper geometry — export via **File → Export Selected** as STL or 3MF for fabrication workflows, or STEP for CAD exchange.

## License

This project is licensed under the [MIT License](LICENSE).
