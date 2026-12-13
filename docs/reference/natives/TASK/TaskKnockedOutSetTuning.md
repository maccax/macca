---
name: TaskKnockedOutSetTuning
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskKnockedOutSetTuning

Adjusts a tuning value on the knocked-out task.

```lua
TaskKnockedOutSetTuning(ped: Ped, tuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `tuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 0.

## Returns

No return value.

## Notes

Client only.
