---
name: TaskVehicleDriveToCoord2
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleDriveToCoord2

Directs the driver towards coordinates using an alternative driving task.

```lua
TaskVehicleDriveToCoord2(vehicle: Vehicle, destination: vector3, speed: number, drivingStyle: uint32, mode: integer, stopDistance: number, approachDistance: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `stopDistance` (number): Distance from the destination at which to stop.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 10.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the driver of this car takes it to this place, and stops within five metres
local function driveTo(car, place)
    TaskVehicleDriveToCoord2(car, place, 15.0, 1065091, 0, 5.0, 5.0)
end
```
