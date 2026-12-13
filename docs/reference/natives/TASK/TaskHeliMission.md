---
name: TaskHeliMission
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskHeliMission

Assigns a helicopter mission to the pilot.

```lua
TaskHeliMission(ped: Ped, vehicle: Vehicle, targetVehicle: Vehicle, targetPed: Ped, destination: vector3, missionType: integer, speed: number, radius: number, heading: number, height: integer, flightTuning: number, missionFlags: uint32, extraDataA: bytes[16], extraDataB: bytes[16]): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `targetVehicle` (Vehicle): Other vehicle serving as the target.
- `targetPed` (Ped): Other character serving as the target.
- `destination` (vector3): World position to reach, in x, y, z order.
- `missionType` (integer): Numeric selector for the vehicle mission. Observed values include 4, 8, 18.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command. Observed values include 9.
- `radius` (number): Radius of the relevant area in world distance units.
- `heading` (number): Target heading in the game’s angular convention, in radians. Observed values include -1.
- `height` (integer): Requested flight height. The reference altitude is unconfirmed. Observed values include 60, 100.
- `flightTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include -1, 0, 275.
- `missionFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 0.
- `extraDataA` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `extraDataB` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The helicopter and pilot must be valid. The order of the target data and the meaning of the trailing records still need confirmation.

## Example

```lua
-- TaskHeliMission requires a verified, initialised record.
```
