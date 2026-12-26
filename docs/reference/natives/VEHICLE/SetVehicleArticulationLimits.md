---
name: SetVehicleArticulationLimits
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleArticulationLimits

Sets joint limits on matching vehicle mechanisms.

```lua
SetVehicleArticulationLimits(vehicle: Vehicle, axisIndex: integer, firstLimit: number, secondLimit: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `axisIndex` (integer): Select 0, 1 or 2.
- `firstLimit` (number): First stop within the model limits.
- `secondLimit` (number): Second stop within the model limits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleArticulationLimits(GetVehiclePedIsUsing(PlayerPedId()), 0, 1.0, 1.0)
```
