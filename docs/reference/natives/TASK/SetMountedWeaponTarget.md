---
name: SetMountedWeaponTarget
kind: native
category: TASK
status: experimental
confidence: probable
---

# SetMountedWeaponTarget

Assigns a target to the ped’s mounted weapon.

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

Client only.
