---
name: TaskVehicleMissionPedTarget
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleMissionPedTarget

Assigns a driving mission targeting a ped.

```lua
TaskVehicleMissionPedTarget(ped: Ped, vehicle: Vehicle, targetPed: Ped, missionType: integer, speed: number, drivingStyle: uint32, radius: number, approachDistance: number, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetPed` (Ped): Other character serving as the target.
- `missionType` (integer): Numeric selector for the vehicle mission.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood.
- `radius` (number): Radius of the relevant area in world distance units.
- `approachDistance` (number): Distance setting for the final approach. Its switching condition is unconfirmed.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
