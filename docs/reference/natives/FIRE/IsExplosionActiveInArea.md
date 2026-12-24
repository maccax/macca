---
name: IsExplosionActiveInArea
kind: native
category: FIRE
status: stable
confidence: strong
---

# IsExplosionActiveInArea

Checks for an active explosion whose centre lies in the box.

```lua
IsExplosionActiveInArea(filterType: integer, cornerA: vector3, cornerB: vector3): boolean
```

## Parameters

- `filterType` (integer): Explosion type to match. -1 matches all types. This query accepts 0 through 67 for a specific type and returns false outside -1 through 67.
- `cornerA` (vector3): First corner of an axis-aligned world box, in metres. The corners can be supplied in either order.
- `cornerB` (vector3): Opposite corner in world metres. The test includes the box faces.

## Returns

true when an active matching explosion is inside the box.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- an explosion of any kind (-1), within ten metres of the player
local at, reach = GetEntityCoords(PlayerPedId()), vector3(10.0, 10.0, 10.0)
print(IsExplosionActiveInArea(-1, at - reach, at + reach))
```

See also: IsExplosionInSphere, IsExplosionInArea, IsExplosionInVolume
