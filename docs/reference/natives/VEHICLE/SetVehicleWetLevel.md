---
name: SetVehicleWetLevel
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleWetLevel

Sets the vehicle's wetness level.

```lua
SetVehicleWetLevel(vehicle: Vehicle, level: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `level` (number): Fraction from 0 (none) to 1 (maximum). Observed values include 0.

## Returns

No return value.

## Notes

Client only. Finite values are clamped to the interval 0 through 1. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleWetLevel(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

See also: SetVehicleMudLevel
