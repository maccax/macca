---
name: SetVehicleMudLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleMudLevel

Sets the amount of mud on the vehicle.

```lua
SetVehicleMudLevel(vehicle: Vehicle, level: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `level` (number): Fraction from 0 (none) to 1 (maximum). Observed values include 0.

## Returns

No return value.

## Notes

Client only. Use values from 0 (clean) to 1 (maximum mud). Values outside the interval are ignored. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleMudLevel(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```

See also: SetVehicleWetLevel
