# Y-Zipper for SolidCraft v0.1.0 · Review draft

This package targets SolidCraft 0.58.0 and is ready for CAD and print-coupon review.

- `y-zipper-0.1.0.zip` installs via SolidCraft Preferences → Plugins.
- `y-zipper-models-0.1.0.zip` holds native designs, STEP, STL, a fit-coupon 3MF, snapshots and test reports.
- `SHA256SUMS.txt` records package checksums.

Windows validation passed 6 Rust tests, 15 SolidCraft plugin cases, the native MCP lifecycle, desktop generation/regeneration/Undo/save, eight STEP round trips and 15 STL/3MF imports.

The initial tooth is an experimental interpretation of Y-Zipper. Grasshopper parity, 3D print fit and strength remain unverified. Circular-arc output is assembled only. The first physical review should use the 32 mm, four-tooth fit coupon and the clearance comparison.
