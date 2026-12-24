---
name: GetInteriorAtCoords
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# GetInteriorAtCoords

Looks up the interior at a world position.

```lua
GetInteriorAtCoords(position: vector3): integer
```

## Parameters

- `position` (vector3): A point inside the interior, a metre above its floor: [interiors.md](../../interiors.md) has the floor of each one.

## Returns

The number of the interior, for the other functions of interiors.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
-- the flat of this building
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
```

See also: GetInteriorFromEntity, IsValidInterior, IsInteriorEntitySetActive, GetInteriorFromCollision
