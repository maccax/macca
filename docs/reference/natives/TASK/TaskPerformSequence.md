---
name: TaskPerformSequence
kind: native
category: TASK
status: stable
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

Client only. Requires the owning script VM and access to VM calls. Use a sequence created by the owning script. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
TaskPerformSequence(PlayerPedId(), sequence)
ClearSequenceTask(sequence)
```
