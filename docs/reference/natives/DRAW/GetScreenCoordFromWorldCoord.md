---
name: GetScreenCoordFromWorldCoord
kind: native
category: DRAW
status: stable
confidence: verified
---

# GetScreenCoordFromWorldCoord

Projects a world point onto the screen and reports projection success.

```lua
GetScreenCoordFromWorldCoord(position: vector3): (boolean, number, number)
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.

## Returns

- `projected` (boolean): True on a successful screen projection.
- `screenX` (number): Projected horizontal coordinate.
- `screenY` (number): Projected vertical coordinate.

## Notes

Client only. A failed projection can write -1 to both output coordinates. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local projected, screenX, screenY = GetScreenCoordFromWorldCoord(GetEntityCoords(PlayerPedId()))
print(projected, screenX, screenY)
```

See also: GetScreenResolution, GetAspectRatio, GetHudScreenPositionFromWorldPosition, IsSphereVisible
