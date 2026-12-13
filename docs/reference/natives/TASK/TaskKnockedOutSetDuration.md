---
name: TaskKnockedOutSetDuration
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskKnockedOutSetDuration

Changes the duration of the ped's knocked-out task.

```lua
TaskKnockedOutSetDuration(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 0.

## Returns

No return value.

## Notes

Client only.
