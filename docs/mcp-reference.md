# MCP reference

All nine entries are namespaced under `y-zipper`. The server supplies input schemas on every `tools/list`. `plugin.tools({name})` also supplies the installed package’s approval hash when needed.

| Entry | Effect | Input and output |
| --- | --- | --- |
| `describe` | Read | `{}` → version, units, paths, modes, limits and defaults |
| `validate` | Read | Design fields → resolved plan, warnings and accepted settings |
| `generate` | Edit | Design fields → stable ID, body names, plate groups, measurements, zipped interference count |
| `inspect` | Read | `{model_id}` → stored design, measurements, current edit token |
| `regenerate` | Edit | `{model_id, ...changedFields}` → replacement geometry with the same ID |
| `list-presets` | Read | `{}` → example designs and coupon kinds |
| `generate-test-piece` | Edit | `{kind}` where kind is `fit`, `clearance` or `bridge` → variants and body groups |
| `list-models` | Read | `{}` → recorded models in the current design |
| `remove` | Edit | `{model_id}` → removed ID after removing its own features |

[Design JSON Schema](../schemas/design.schema.json) · [Sample requests and response](../examples/mcp-examples.json)

Use `path: "straight"` or `"arc"`. Straight length is in mm. Arc length is `radius_mm × |bend radians|` and the command uses `arc_radius_mm` for the radius. Arc radius must be at least twice the section side. Use 5–180° magnitude. `flat` accepts straight paths. The automatic count is the floor of centreline length divided by nominal pitch. Explicit `tooth_count` accepts 2–96. The resulting pitch must be 3–50 mm. Clearance must be less than one eighth of actual pitch. A split supports up to eight plates. Each is a separate part group. The schema records the cross-section, bridge and build-volume limits.

For apps that only expose the generic MCP tools, use `call_command` and call `plugin.tools` or the namespaced command. For a guarded update pass the exact `approval` from `plugin.tools` at the same wrapper level as `expected_design` and `params`. For direct named tools supply the declared arguments only. Input errors identify the field and a corrective change. A refused plugin operation leaves the authored document unchanged. Remove or replace without downstream operations, or keep the original finished model and create a separate new one.
