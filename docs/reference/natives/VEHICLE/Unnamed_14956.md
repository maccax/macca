---
name: Unnamed_14956
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# Unnamed_14956

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a game task for a vehicle request. The immediate 64-bit result belongs to the task and is not a vehicle handle.

```lua
Unnamed_14956(vehicle: Vehicle, mode: integer, firstFlag: boolean, secondFlag: boolean, context: int64, taskToken: uint32): int64
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `mode` (integer): Processing mode. The full mapping is not confirmed yet. Seen in the game: 0, 1.
- `firstFlag` (boolean): Storage for the first boolean flag. Seen in the game: 0, 1.
- `secondFlag` (boolean): Storage for the second boolean flag. Seen in the game: 0.
- `context` (int64): 64-bit value in position 5. What exactly it is for is not known yet.
- `taskToken` (uint32): Completion token supplied by the game task system. Seen in the game: 30835, 44026.

## Returns

64-bit value.

## Notes

Experimental client call. A game task context and completion token are required.

See also: GetVehicleDoorAngleRatio, GetVehicleDoorLockStatus

Nobody knows its real name yet: `Unnamed_14956` is a placeholder. An idea? Open an issue.
