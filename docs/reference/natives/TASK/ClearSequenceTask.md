---
name: ClearSequenceTask
kind: native
category: TASK
status: stable
confidence: verified
---

# ClearSequenceTask

Releases a sequence. Its number is worth nothing afterwards.

```lua
ClearSequenceTask(sequenceId: integer): void
```

## Parameters

- `sequenceId` (integer): The number OpenSequenceTask gave.

## Returns

No return value.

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
