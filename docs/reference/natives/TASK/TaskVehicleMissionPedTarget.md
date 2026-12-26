---
name: TaskVehicleMissionPedTarget
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleMissionPedTarget

Assigns a driving mission targeting a ped.

```lua
TaskVehicleMissionPedTarget(ped: Ped, vehicle: Vehicle, targetPed: Ped, missionType: integer, speed: number, drivingStyle: uint32, radius: number, approachDistance: number, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetPed` (Ped): Other character serving as the target.
- `missionType` (integer): Numeric selector for the vehicle mission.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `radius` (number): Radius of the relevant area in metres.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is not confirmed yet.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function goAfterMe(driver, car, mission)
    TaskVehicleMissionPedTarget(driver, car, PlayerPedId(), mission, 15.0, 1065091, 10.0, 5.0)
end
```
