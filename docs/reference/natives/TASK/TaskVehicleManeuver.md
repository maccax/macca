---
name: TaskVehicleManeuver
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskVehicleManeuver

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares a vehicle task using a reference, a destination-related value, a floating-point setting and selectors.

```lua
TaskVehicleManeuver(vehicle: Vehicle, mode: integer, destination: bytes[16], value: number, flags: integer): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `mode` (integer): Maneuver code, values one through six observed.
- `destination` (bytes[16]): Destination block passed by value, sometimes zero-initialized.
- `value` (number): Maneuver setting in unknown units.
- `flags` (integer): Driving task options, preserve the intended combination.

## Returns

No return value.

## Notes

Experimental client call.

See also: TaskVehicleDriveToDestination
