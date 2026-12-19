---
name: GetInteriorAtCoordsWithType
kind: native
category: INTERIOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInteriorAtCoordsWithType(GetEntityCoords(PlayerPedId()), 0))
```
