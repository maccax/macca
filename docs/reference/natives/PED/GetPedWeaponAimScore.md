---
name: GetPedWeaponAimScore
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedWeaponAimScore

Computes a directional score from a ped, a target entity and a vector using normalized directions. Certain invalid states yield zero.

```lua
GetPedWeaponAimScore(ped: Ped, entity: Entity, position: vector3, checkState: boolean): number
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `entity` (Entity): Entity to resolve.
- `position` (vector3): Three components. Their coordinate system and units are not confirmed yet.
- `checkState` (boolean): Boolean switch. Its effect is not confirmed yet.

## Returns

Single-precision number. Its unit is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function aimScore(ped, target)
    return GetPedWeaponAimScore(ped, target, GetEntityCoords(target), true)
end
```
