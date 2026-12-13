---
name: TaskPutPedDirectlyIntoCover
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskPutPedDirectlyIntoCover

Moves the ped directly into cover.

```lua
TaskPutPedDirectlyIntoCover(ped: Ped, coverPosition: vector3, timeoutMs: integer, optionA: boolean, mode: integer, coverOption: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `coverPosition` (vector3): World position at which cover is sought.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `coverOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
