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
- `screenX` (number): From 0 at the left of the picture to 1 at the right.
- `screenY` (number): From 0 at the top to 1 at the bottom.

## Notes

Client only. A failed projection can write -1 to both output coordinates. Seen in game on 20/12/2026: points on two characters fall on them within a few pixels, with a script camera too.

## Example

```lua
local projected, screenX, screenY = GetScreenCoordFromWorldCoord(GetEntityCoords(PlayerPedId()))
print(projected, screenX, screenY)
```

See also: GetWorldCoordFromScreenCoord, GetScreenResolution, GetAspectRatio, GetHudScreenPositionFromWorldPosition, IsSphereVisible
