---
name: GetInteriorLocationAndNamehash
kind: native
category: INTERIOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local positionOut, nameKey = GetInteriorLocationAndNamehash(0)
print(positionOut, nameKey)
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
