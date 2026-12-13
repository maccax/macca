---
name: TaskVehicleDriveToDestination2
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleDriveToDestination2

Sets a driving destination using the shorter destination-task form.

```lua
TaskVehicleDriveToDestination2(vehicle: Vehicle, destination: vector3, speed: number, drivingStyle: uint32, mode: integer, stopDistance: number, approachDistance: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `stopDistance` (number): Distance from the destination at which to stop.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is unconfirmed. Observed values include 1.0.

## Returns

No return value.

## Notes

Client only.
