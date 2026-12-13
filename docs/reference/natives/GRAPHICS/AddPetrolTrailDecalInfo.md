---
name: AddPetrolTrailDecalInfo
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddPetrolTrailDecalInfo

Adds a point to the current petrol decal trail.

```lua
AddPetrolTrailDecalInfo(position: vector3, trailValue: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `trailValue` (number): Point opacity multiplier applied to the trail alpha channel.

## Returns

No return value.

See also: EndPetrolTrailDecals, StartPetrolTrailDecals
