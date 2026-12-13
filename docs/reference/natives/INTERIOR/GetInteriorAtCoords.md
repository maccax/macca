---
name: GetInteriorAtCoords
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# GetInteriorAtCoords

Looks up the interior at a world position.

```lua
GetInteriorAtCoords(position: vector3): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

The interior number found by the lookup.

## Notes

Client only.

See also: GetInteriorFromEntity, IsValidInterior, IsInteriorEntitySetActive, GetInteriorFromCollision
