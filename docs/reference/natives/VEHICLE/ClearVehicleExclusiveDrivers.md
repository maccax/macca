---
name: ClearVehicleExclusiveDrivers
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# ClearVehicleExclusiveDrivers

Removes the exclusive drivers set by SetVehicleExclusiveDriver: any ped may take the wheel again.

```lua
ClearVehicleExclusiveDrivers(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose exclusive drivers are removed.

## Returns

No return value.

## Notes

Client only. Resets the vehicle's two exclusive-driver slots to the empty handle (131071 each).

See also: SetVehicleExclusiveDriver
