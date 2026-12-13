---
name: TaskLeaveAnyVehicle
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskLeaveAnyVehicle

Tells the ped to leave its current vehicle.

```lua
TaskLeaveAnyVehicle(ped: Ped, delayMs: integer, exitFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `delayMs` (integer): Delay associated with the exit request, in milliseconds. Observed values include 0.
- `exitFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 0, 80, 1, 528, 8257, 33024, 67108929.

## Returns

No return value.

## Notes

Client only.
