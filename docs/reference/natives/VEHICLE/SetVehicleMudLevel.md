---
name: SetVehicleMudLevel
kind: native
category: VEHICLE
status: experimental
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

Client only. Use values from 0 (clean) to 1 (maximum mud). Values outside the interval are ignored.

See also: SetVehicleWetLevel
