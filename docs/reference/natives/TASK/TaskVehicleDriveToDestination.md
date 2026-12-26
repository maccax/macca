---
name: TaskVehicleDriveToDestination
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleDriveToDestination

Directs the driver to a destination in the supplied vehicle.

```lua
TaskVehicleDriveToDestination(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, drivingStyle: uint32, mode: integer, stopDistance: number, approachDistance: number, optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Seen in the game: 35, 40, 100.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `stopDistance` (number): Distance from the destination at which to stop.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is not confirmed yet. Seen in the game: 5, 1.0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. The destination is a world position. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'driver' takes the car to this place, and stops within five metres
local function driveTo(driver, car, place)
    TaskVehicleDriveToDestination(driver, car, place, 15.0, 1065091, 0, 5.0, 5.0)
end
```
