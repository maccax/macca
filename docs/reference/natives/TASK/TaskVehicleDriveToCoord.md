---
name: TaskVehicleDriveToCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveToCoord

Tells the driver to take the vehicle to a world position.

```lua
TaskVehicleDriveToCoord(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, mode: integer, drivingStyle: uint32, stopDistance: number, approachDistance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `stopDistance` (number): Distance from the destination at which to stop.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is not confirmed yet.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'driver' takes the car to this place, and stops within five metres
local function driveTo(driver, car, place)
    TaskVehicleDriveToCoord(driver, car, place, 15.0, 0, 1065091, 5.0, 5.0)
end
```
