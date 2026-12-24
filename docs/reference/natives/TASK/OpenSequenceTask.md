---
name: OpenSequenceTask
kind: native
category: TASK
status: stable
confidence: verified
---

# OpenSequenceTask

Starts recording a sequence of tasks and returns its number.

```lua
OpenSequenceTask(): integer
```

## Returns

- `sequence` (integer): The number of the new sequence.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
TaskPerformSequence(PlayerPedId(), sequence)
ClearSequenceTask(sequence)
```
