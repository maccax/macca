---
name: TaskVehicleDriveTowardsEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveTowardsEntity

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskVehicleDriveTowardsEntity(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), 1.0, 0, 0, 1.0)
```
