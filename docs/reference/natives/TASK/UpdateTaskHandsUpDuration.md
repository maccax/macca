---
name: UpdateTaskHandsUpDuration
kind: native
category: TASK
status: experimental
confidence: strong
---

# UpdateTaskHandsUpDuration

Changes the duration of the ped's hands-up task.

```lua
UpdateTaskHandsUpDuration(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.

## Returns

No return value.

## Notes

Client only.
