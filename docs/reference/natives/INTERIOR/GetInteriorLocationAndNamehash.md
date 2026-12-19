---
name: GetInteriorLocationAndNamehash
kind: native
category: INTERIOR
status: experimental
confidence: verified
---

# GetInteriorLocationAndNamehash

Writes the interior's location and name key.

```lua
GetInteriorLocationAndNamehash(interior: integer): (vector3, int64)
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

- `positionOut` (vector3): Resulting world position.
- `nameKey` (int64): 64-bit name key.

## Notes

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
