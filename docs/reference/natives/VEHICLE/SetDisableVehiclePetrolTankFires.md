---
name: SetDisableVehiclePetrolTankFires
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetDisableVehiclePetrolTankFires

Controls suppression of fuel-tank fires on the vehicle.

```lua
SetDisableVehiclePetrolTankFires(vehicle: Vehicle, disabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `disabled` (boolean): Suppresses the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDisableVehiclePetrolTankFires(GetVehiclePedIsUsing(PlayerPedId()), true)
```
