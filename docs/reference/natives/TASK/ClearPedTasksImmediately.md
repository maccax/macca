---
name: ClearPedTasksImmediately
kind: native
category: TASK
status: experimental
confidence: probable
---

# ClearPedTasksImmediately

Interrupts the ped's current tasks immediately.

```lua
ClearPedTasksImmediately(ped: Ped, clearOption: boolean, immediateOption: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `clearOption` (boolean): Enables an additional cancellation path. The subset of behaviours affected is unconfirmed. Accepts true or false.
- `immediateOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
