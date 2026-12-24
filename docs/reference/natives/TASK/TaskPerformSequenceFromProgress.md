---
name: TaskPerformSequenceFromProgress
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskPerformSequenceFromProgress

Starts sequence playback from specified progress indices.

```lua
TaskPerformSequenceFromProgress(ped: Ped, sequenceId: integer, startIndex: integer, endIndex: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `sequenceId` (integer): ID of a sequence recorded by the script. Use its returned ID.
- `startIndex` (integer): Start position within the sequence.
- `endIndex` (integer): End position within the sequence.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. The internal start index must be below 16. Nonnegative end indices must also be below 16. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
TaskPerformSequenceFromProgress(PlayerPedId(), sequence, 1, -1)
```
