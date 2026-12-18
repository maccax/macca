---
name: SetVehicleExclusiveDriver
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleExclusiveDriver

Designates an exclusive driver for the vehicle.

```lua
SetVehicleExclusiveDriver(vehicle: Vehicle, driver: Ped, driverOption: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `driver` (Ped): Character designated as the driver.
- `driverOption` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed. Observed values include 0.

## Returns

No return value.

## Notes

Client only.

See also: ClearVehicleExclusiveDrivers
