---
name: TaskVehicleDriveToCoordWithMode
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleDriveToCoordWithMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tasks the driver with reaching a position using an explicit travel mode.

```lua
TaskVehicleDriveToCoordWithMode(ped: Ped, vehicle: Vehicle, destination: vector3, speed: number, drivingFlags: uint32, stopRange: number, mode: integer): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `vehicle` (Vehicle): Vehicle to inspect or change.
- `destination` (vector3): Target world position.
- `speed` (number): Requested travel speed.
- `drivingFlags` (uint32): Driving style flags.
- `stopRange` (number): Desired stopping distance.
- `mode` (integer): Travel mode, 4 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- drivingFlags: driving style flags
-- mode: travel mode, 4 observed
TaskVehicleDriveToCoordWithMode(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), GetEntityCoords(PlayerPedId()), 1.0, drivingFlags, 1.0, mode)
```
