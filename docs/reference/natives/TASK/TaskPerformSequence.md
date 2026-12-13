---
name: TaskPerformSequence
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskPerformSequence

Tells the ped to carry out a recorded sequence.

```lua
TaskPerformSequence(ped: Ped, sequenceId: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `sequenceId` (integer): ID of a sequence recorded by the script. Use its returned ID.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Use a sequence created by the owning script.
