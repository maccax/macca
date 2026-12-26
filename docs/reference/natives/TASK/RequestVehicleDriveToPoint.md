---
name: RequestVehicleDriveToPoint
kind: native
category: TASK
status: experimental
confidence: strong
---

# RequestVehicleDriveToPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks a vehicle to reach a point using preset driving options.

```lua
RequestVehicleDriveToPoint(taskVehicle: Vehicle, position: vector3, driveSpeed: number): void
```

## Parameters

- `taskVehicle` (Vehicle): Valid vehicle to receive the task.
- `position` (vector3): World position.
- `driveSpeed` (number): Requested driving speed in task units.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestVehicleDriveToPoint(taskVehicle, position, driveSpeed)
```
