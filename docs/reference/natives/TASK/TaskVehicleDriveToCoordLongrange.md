---
name: TaskVehicleDriveToCoordLongrange
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveToCoordLongrange

Queues a vehicle-driving task towards a world destination with speed, driving flags and a distance parameter.

```lua
TaskVehicleDriveToCoordLongrange(driver: Ped, vehicle: Vehicle, destination: vector3, speed: number, drivingFlags: integer, distance: number): void
```

## Parameters

- `driver` (Ped): Driver assigned to the task.
- `vehicle` (Vehicle): Current vehicle handle.
- `destination` (vector3): Destination in world coordinates in x, y, z order.
- `speed` (number): Requested travel speed, unit not confirmed yet.
- `drivingFlags` (integer): Combined driving options for the trip.
- `distance` (number): Distance passed to the task, likely the stopping tolerance.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' takes the car to a place far away
local function driveFar(driver, car, place)
    TaskVehicleDriveToCoordLongrange(driver, car, place, 15.0, 1065091, 5.0)
end
```

See also: ClearVehicleTasks, GetScriptTaskStatus
