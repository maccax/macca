---
name: IsProjectileTypeInArea
kind: native
category: MISC
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
