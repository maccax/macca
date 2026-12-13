---
name: TaskClearLookAt
kind: native
category: TASK
status: experimental
confidence: verified
---

# TaskClearLookAt

Clears the ped's scripted look target.

```lua
TaskClearLookAt(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. The target is cleared without waiting for the ped to turn its head back.
