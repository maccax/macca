---
name: TaskLeaveVehicle
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskLeaveVehicle

Tells the ped to exit a particular vehicle.

```lua
TaskLeaveVehicle(ped: Ped, vehicle: Vehicle, exitFlags: uint32, exitData: bytes[16], exitTuning: bytes[8], delayMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `exitFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 0, 1, 8.
- `exitData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `exitTuning` (bytes[8]): Inline 8-byte record. Field meanings and initialisation requirements are only partly known.
- `delayMs` (integer): Delay associated with the exit request, in milliseconds. Observed values include 0, 500.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use. The packed tuning word contains a float and a second 32-bit field. The final delay is in milliseconds.

## Example

```lua
-- TaskLeaveVehicle requires a verified, initialised record.
```
