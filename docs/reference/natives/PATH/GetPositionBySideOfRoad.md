---
name: GetPositionBySideOfRoad
kind: native
category: PATH
status: stable
confidence: strong
---

# GetPositionBySideOfRoad

Finds a roadside point using a side selector and reports whether the search succeeded.

```lua
GetPositionBySideOfRoad(position: vector3, side: integer): (boolean, vector3)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `side` (integer): Road side, -1, 0 or 1. The exact mapping is unknown.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, positionOut = GetPositionBySideOfRoad(GetEntityCoords(PlayerPedId()), 0)
print(found, positionOut)
```
