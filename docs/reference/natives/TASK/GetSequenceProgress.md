---
name: GetSequenceProgress
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetSequenceProgress

Returns the ped's progress index within a task sequence.

```lua
GetSequenceProgress(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

The ped's progress index within a task sequence.

## Notes

Client only.
