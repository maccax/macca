---
name: TaskVehicleDriveWander
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleDriveWander

Assigns the driver a free-roaming driving task.

```lua
TaskVehicleDriveWander(ped: Ped, vehicle: Vehicle, speed: number, drivingStyle: uint32, driveOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Common observed values include 16, 50, 90, 60, 100, 3.5, 10, 35.
- `drivingStyle` (uint32): How to drive: add the numbers of [numbers.md](../../numbers.md) together, for example 1 (stops for cars) + 128 (stops at the lights).
- `driveOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The driving style is a combination of flags. The last argument is a true/false switch. The speed unit and the switch's effect are not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'driver' goes around the city, and stops for cars (1) and at the lights (128)
local function driveAround(driver, car)
    TaskVehicleDriveWander(driver, car, 16.0, 1 + 128)
end
```
