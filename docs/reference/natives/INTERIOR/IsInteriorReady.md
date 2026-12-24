---
name: IsInteriorReady
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# IsInteriorReady

Says whether the game has loaded an interior: it does when the player comes near.

```lua
IsInteriorReady(interior: integer): boolean
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

True if the specified interior is ready for use, otherwise false.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
-- is the flat loaded?
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
print(interior ~= 0 and IsInteriorReady(interior))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
