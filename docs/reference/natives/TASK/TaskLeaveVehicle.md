---
name: TaskLeaveVehicle
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskLeaveVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tells the ped to exit a particular vehicle.

```lua
TaskLeaveVehicle(ped: Ped, vehicle: Vehicle, exitFlags: uint32, relatedPed: Ped, exitTuning: bytes[8], delayMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `exitFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 1, 8.
- `relatedPed` (Ped): Ped involved in the exit. Use zero if absent. The exact role depends on the task.
- `exitTuning` (bytes[8]): Eight bytes containing a single-precision value and a 32-bit word. Their roles are uncertain.
- `delayMs` (integer): Delay associated with the exit request, in milliseconds. Seen in the game: 0, 500.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The packed tuning word contains a float and a second 32-bit field. The final delay is in milliseconds.
