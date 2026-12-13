---
name: GetCoordsOfProjectileTypeWithinDistance
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetCoordsOfProjectileTypeWithinDistance

Searches for a nearby projectile of a specified type and writes its position when found.

```lua
GetCoordsOfProjectileTypeWithinDistance(ped: Ped, projectileHash: Hash, radius: number, positionOut: out vector3, filterA: boolean, filterB: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `projectileHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
