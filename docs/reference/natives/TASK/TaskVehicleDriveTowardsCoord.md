---
name: TaskVehicleDriveTowardsCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveTowardsCoord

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskVehicleDriveTowardsCoord(GetVehiclePedIsUsing(PlayerPedId()), GetEntityCoords(PlayerPedId()), 1.0, 0, 0, 1.0)
```
