# Architecture

`yzipper-core` resolves a finite set of validated design settings into lengths, tooth counts, placements, rectangular bridge profiles and tooth profiles. A requested nominal pitch yields a whole tooth count rounded down. The actual pitch redistributes that count across the full length. An explicit tooth count takes precedence. Flat layout balances whole pitches across virtual plates and leaves 4 mm margins and row gaps. The model is placed in millimetres and degrees.

`yzipper-solidcraft` consumes that plan through one official command component. The straight path fixes two native sketches per strip. One carries the bridge outline, and the other uses a rectangular pattern of the tooth outline. Targeted extrusions join the teeth to the bridge. The arc path derives section frames analytically from the signed sweep. It revolves a bridge and three overlapping parts of a seed tooth, copies the seed with a circular pattern, then joins it to its named bridge. Arc teeth have square ends. The axial positions follow centreline arc length.

The component keeps a versioned registry through `storage.get` and `storage.set`. Each record stores its ID, settings, plugin version, body names and feature IDs. The model lives in ordinary editable SolidCraft sketches, bodies and features. Regeneration replaces owned geometry, and keeps the model ID. Unrelated geometry is protected by checking body feature ownership, comparing the actual deletion set and rejecting dependent failures. The host applies the entire operation atomically as one undo step.

The manifest supplies the desktop controls and exposes the same operations on SolidCraft's MCP server. Read entries have the host's read-only effect. No network, file or app command group is required. CLI exports and samples use ordinary host commands outside the plugin. The invocation requests 64 MiB memory, 1 billion units of fuel, 5 seconds of guest time and at most 256 host calls. Native CAD time is reported independently in the integration logs.

## Straight fittings

The fitting core defines the slider as three separated inlet passages, a tapered cavity, and an inner triangular guide connected by entry ribs. The outlet supports the centre of each strip face and clears neighbouring tooth tips in its corner reliefs. Section coordinates vary linearly along the axis. Native lofts and a targeted union build the slider as one solid in its upright print orientation.

The straight joint uses triangular spigots, lead-ins and a shoulder. It aligns and seats two rods by slip fit. It has no positive axial lock. Dimensions can be entered explicitly or copied from a saved straight model. The source ID and resolved parameters are recorded with the fitting. Storage format 2 includes fitting records and reads the earlier format 1. Fittings have separate IDs and do not mutate their reference strips.
