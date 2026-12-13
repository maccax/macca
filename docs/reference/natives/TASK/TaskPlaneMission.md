---
name: TaskPlaneMission
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskPlaneMission

Assigns an aeroplane mission to the pilot.

```lua
TaskPlaneMission(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, targetPed: Ped, destination: vector3, missionType: integer, speed: number, radius: number, heading: number, height: integer, extraDataA: bytes[16], extraDataB: bytes[16]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `targetPed` (Ped): Other character serving as the target.
- `destination` (vector3): World position to reach, in x, y, z order.
- `missionType` (integer): Numeric selector for the vehicle mission.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.
- `radius` (number): Radius of the relevant area in world distance units.
- `heading` (number): Target heading in the game’s angular convention, in radians.
- `height` (integer): Requested flight height. The reference altitude is unconfirmed. Observed values include 100.
- `extraDataA` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `extraDataB` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskPlaneMission requires a verified, initialised record.
```
