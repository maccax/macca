---
name: TaskBoatMission
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskBoatMission

Assigns a boat mission to the driver.

```lua
TaskBoatMission(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, targetPed: Ped, destination: vector3, missionType: integer, speed: number, drivingStyle: uint32, radius: number, missionFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `targetPed` (Ped): Other character serving as the target.
- `destination` (vector3): World position to reach, in x, y, z order.
- `missionType` (integer): Numeric selector for the vehicle mission. Observed values include 8, 26.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Observed values include 1064983.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 5, 15.
- `missionFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 7.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'pilot' takes the boat to this place; 0 and 0: no vehicle and nobody to go after
local function sailTo(pilot, boat, place)
    TaskBoatMission(pilot, boat, 0, 0, place, 8, 10.0, 0, 5.0, 0)
end
```
