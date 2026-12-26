---
name: TaskVehicleFollowWaypointRecording
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleFollowWaypointRecording

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the driver to follow a recorded route in the given vehicle.

```lua
TaskVehicleFollowWaypointRecording(ped: Ped, vehicle: Vehicle, recordingId: integer, startPoint: integer, drivingFlags: integer, option56: integer, option64: integer, speed: number, flag80: boolean, value88: number, flag96: boolean, option104: integer, value112: number, option120: integer, routeOptions: bytes[24], option152: integer = 30, value160: number = 0, flag168: boolean = false, value176: number = 0, value184: number = -1): void
```

## Parameters

- `ped` (Ped): Driver assigned to the task.
- `vehicle` (Vehicle): Vehicle to drive.
- `recordingId` (integer): Probable route ID.
- `startPoint` (integer): Probable starting index.
- `drivingFlags` (integer): Probable driving flags.
- `option56` (integer): Integer route option, exact role unknown.
- `option64` (integer): Integer route option, exact role unknown.
- `speed` (number): Probable speed parameter.
- `flag80` (boolean): Route switch, exact effect unknown.
- `value88` (number): Floating-point route setting, unit unknown.
- `flag96` (boolean): Route switch, exact effect unknown.
- `option104` (integer): Integer route option, exact role unknown.
- `value112` (number): Floating-point route setting, unit unknown.
- `option120` (integer): Integer route option, exact role unknown.
- `routeOptions` (bytes[24]): Route options packed into 24 bytes.
- `option152` (integer): Integer route option, exact role unknown.
- `value160` (number): Floating-point route setting, unit unknown.
- `flag168` (boolean): Route switch, exact effect unknown.
- `value176` (number): Floating-point route setting, unit unknown.
- `value184` (number): Floating-point route setting, unit unknown.

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.
