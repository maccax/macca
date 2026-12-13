---
name: IsProjectileTypeWithinDistance
kind: native
category: MISC
status: experimental
confidence: probable
---

# IsProjectileTypeWithinDistance

Checks for projectiles of a given type within a radius.

```lua
IsProjectileTypeWithinDistance(center: vector3, projectileHash: Hash, radius: number, playerOnly: boolean): boolean
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `projectileHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for projectiles of a given type within a radius.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
