---
name: SetVehicleExplodesOnHighExplosionDamage
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleExplodesOnHighExplosionDamage

Controls whether heavy explosive damage can make the vehicle explode.

```lua
SetVehicleExplodesOnHighExplosionDamage(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleExplodesOnHighExplosionDamage(GetVehiclePedIsUsing(PlayerPedId()), true)
```
