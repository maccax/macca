---
name: TaskHandsUp
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskHandsUp

Tells the ped to raise its hands.

```lua
TaskHandsUp(ped: Ped, durationMs: integer, targetPed: Ped, mode: integer, optionA: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `targetPed` (Ped): Other character serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only.
