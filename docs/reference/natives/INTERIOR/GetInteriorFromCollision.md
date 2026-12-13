---
name: GetInteriorFromCollision
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# GetInteriorFromCollision

Finds the interior using the collision information at a world point.

```lua
GetInteriorFromCollision(position: vector3): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

The interior number found by the lookup.

## Notes

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
