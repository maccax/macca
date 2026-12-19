---
name: GetCoordsOfProjectileTypeWithinDistance
kind: native
category: MISC
status: stable
confidence: verified
---

# GetCoordsOfProjectileTypeWithinDistance

Searches for a nearby projectile of a specified type and writes its position when found.

```lua
GetCoordsOfProjectileTypeWithinDistance(ped: Ped, projectileHash: Hash, radius: number, filterA: boolean, filterB: boolean): (boolean, vector3)
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `projectileHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, positionOut = GetCoordsOfProjectileTypeWithinDistance(PlayerPedId(), projectileHash, 1.0, true, true)
print(found, positionOut)
```
