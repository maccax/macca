---
name: CloseSequenceTask
kind: native
category: TASK
status: stable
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

Client only. Requires the owning script VM and access to VM calls. Close the sequence in the script context that opened it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
TaskPerformSequence(PlayerPedId(), sequence)
ClearSequenceTask(sequence)
```
