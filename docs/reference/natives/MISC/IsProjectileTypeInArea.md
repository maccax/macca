---
name: IsProjectileTypeInArea
kind: native
category: MISC
status: stable
confidence: strong
---

# IsProjectileTypeInArea

Checks for a specified projectile type inside a world-space box.

```lua
IsProjectileTypeInArea(lowerCorner: vector3, upperCorner: vector3, projectileHash: Hash, playerOnly: boolean): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.
- `projectileHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for a specified projectile type inside a world-space box.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this kind of projectile, within five metres of the player
local function isAround(projectile)
    local at, reach = GetEntityCoords(PlayerPedId()), vector3(5.0, 5.0, 5.0)
    return IsProjectileTypeInArea(at - reach, at + reach, projectile, false)
end
```
