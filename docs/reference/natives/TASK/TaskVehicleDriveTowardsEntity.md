---
name: TaskVehicleDriveTowardsEntity
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskVehicleDriveTowardsEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests that the vehicle drive toward a target entity.

```lua
TaskVehicleDriveTowardsEntity(taskVehicle: Vehicle, target: Entity, driveSpeed: number, drivingStyle: uint32, driveMode: integer, driveRange: number): void
```

## Parameters

- `taskVehicle` (Vehicle): Valid vehicle to receive the task.
- `target` (Entity): Live target entity.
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
TaskVehicleDriveTowardsEntity(taskVehicle, target, driveSpeed, drivingStyle, driveMode, driveRange)
```
