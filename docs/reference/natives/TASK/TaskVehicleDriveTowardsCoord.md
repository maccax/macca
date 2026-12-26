---
name: TaskVehicleDriveTowardsCoord
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskVehicleDriveTowardsCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests that the vehicle drive toward a point. The zero point is ignored.

```lua
TaskVehicleDriveTowardsCoord(taskVehicle: Vehicle, destination: vector3, driveSpeed: number, drivingStyle: uint32, driveMode: integer, driveRange: number): void
```

## Parameters

- `taskVehicle` (Vehicle): Valid vehicle to receive the task.
- `destination` (vector3): Point to reach, relative to the destination entity when supplied.
- `driveSpeed` (number): Requested driving speed in task units.
- `drivingStyle` (uint32): Driving flags.
- `driveMode` (integer): Known driving mode from 0 through 9.
- `driveRange` (number): Nonnegative driving distance. Its precise reference point is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskVehicleDriveTowardsCoord(taskVehicle, destination, driveSpeed, drivingStyle, driveMode, driveRange)
```
