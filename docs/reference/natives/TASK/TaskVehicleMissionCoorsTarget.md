---
name: TaskVehicleMissionCoorsTarget
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskVehicleMissionCoorsTarget

Assigns a vehicle mission with a coordinate target.

```lua
TaskVehicleMissionCoorsTarget(ped: Ped, vehicle: Vehicle, destination: vector3, missionType: integer, speed: number, drivingStyle: uint32, radius: number, approachDistance: number, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `missionType` (integer): Numeric selector for the vehicle mission. Observed values include 4, 33.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 5.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is unconfirmed. Observed values include 15, 20.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function driveOn(driver, car, place, mission)
    TaskVehicleMissionCoorsTarget(driver, car, place, mission, 15.0, 1065091, 10.0, 5.0)
end
```
