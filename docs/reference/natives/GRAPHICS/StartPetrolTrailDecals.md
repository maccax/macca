---
name: StartPetrolTrailDecals
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# StartPetrolTrailDecals

Begins a sequence of petrol trail decals.

```lua
StartPetrolTrailDecals(trailType: integer, trailValue: number): void
```

## Parameters

- `trailType` (integer): Identifier used to find the petrol trail decal definition.
- `trailValue` (number): Scalar stored for the petrol trail. Its scale is unconfirmed.

## Returns

No return value.

See also: AddPetrolTrailDecalInfo, EndPetrolTrailDecals
