# Straight Y-Zipper fittings

The slider is an upright, one-piece guide with three inlet passages and a shared triangular outlet. The straight joint uses two slip-fit triangular ends and a central insertion shoulder. These are prototype geometries for the plugin’s straight strips.

![Slider inlet with three passages](slider-inlet.png)

![Joint with triangular insertion ends](joint.png)

The `.sc` files contain editable SolidCraft solids. To reproduce the STEP, STL and Bambu A1 3MF sets, run from the repository root:

```powershell
pwsh -File scripts/build.ps1
node scripts/verify-mcp.mjs dist/y-zipper-0.2.0.zip dist/fittings-a1 --fittings
node scripts/verify-exports.mjs dist/fittings-a1
```

Use a fresh output directory. See the [Japanese fitting and print guide](../../docs/fittings.ja.md) and [validation results](../../docs/validation.md).
