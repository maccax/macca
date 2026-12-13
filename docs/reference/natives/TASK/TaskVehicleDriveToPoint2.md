---
name: TaskVehicleDriveToPoint2
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleDriveToPoint2

Directs the driver towards a point with a stopping distance.

```lua
TaskVehicleDriveToPoint2(vehicle: Vehicle, destination: vector3, speed: number, stopDistance: number, drivingStyle: uint32): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command. Observed values include 5.
- `stopDistance` (number): Distance from the destination at which to stop. Observed values include 1.0.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.

## Returns

No return value.

## Notes

Client only.
