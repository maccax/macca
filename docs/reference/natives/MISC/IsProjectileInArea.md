---
name: IsProjectileInArea
kind: native
category: MISC
status: stable
confidence: strong
---

# IsProjectileInArea

Checks for projectiles within the specified world-space bounds.

```lua
IsProjectileInArea(lowerCorner: vector3, upperCorner: vector3, playerOnly: boolean): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for projectiles within the specified world-space bounds.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- something thrown or shot within five metres of the player
local at, reach = GetEntityCoords(PlayerPedId()), vector3(5.0, 5.0, 5.0)
print(IsProjectileInArea(at - reach, at + reach, false))
```
