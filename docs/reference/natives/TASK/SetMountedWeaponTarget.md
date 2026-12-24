---
name: SetMountedWeaponTarget
kind: native
category: TASK
status: stable
confidence: strong
---

# SetMountedWeaponTarget

Changes the target of an active mounted weapon task. Supply either a ped or a vehicle, never both. Use zero for both to aim at a position.

```lua
SetMountedWeaponTarget(ped: Ped, targetPed: Ped, targetVehicle: Vehicle, aimPosition: vector3): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `aimPosition` (vector3): World position used for aiming.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- 'gunner' aims at the player: a character or a vehicle, never both
local function aimAtMe(gunner)
    SetMountedWeaponTarget(gunner, PlayerPedId(), 0, vector3(0.0, 0.0, 0.0))
end
```
