---
name: CloseSequenceTask
kind: native
category: TASK
status: experimental
confidence: strong
---

# CloseSequenceTask

Finishes recording the current task sequence.

```lua
CloseSequenceTask(sequenceId: integer): void
```

## Parameters

- `sequenceId` (integer): ID of a sequence recorded by the script. Use its returned ID.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Close the sequence in the script context that opened it.
