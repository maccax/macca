---
name: GetInteriorAtCoordsWithType
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# GetInteriorAtCoordsWithType

Looks up the interior at a position using a type filter. The filter is a full 64-bit type identifier.

```lua
GetInteriorAtCoordsWithType(position: vector3, interiorType: int64): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `interiorType` (int64): Full 64-bit interior type identifier used to select matching interiors.

## Returns

The interior number found by the lookup.

## Notes

Client only.
