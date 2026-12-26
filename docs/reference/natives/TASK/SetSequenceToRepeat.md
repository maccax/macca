---
name: SetSequenceToRepeat
kind: native
category: TASK
status: stable
confidence: strong
---

# SetSequenceToRepeat

Sets repetition for a recorded task sequence.

```lua
SetSequenceToRepeat(sequenceId: integer, repeatMode: integer): void
```

## Parameters

- `sequenceId` (integer): ID of a sequence recorded by the script. Use its returned ID.
- `repeatMode` (integer): Repetition setting of the indexed sequence.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. The current open sequence accepts four modes, encoded in the low two bits. Their individual repeat behaviours are not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequence = OpenSequenceTask()
SetSequenceToRepeat(sequence, 1)
-- The orders of the sequence go here, one after the other.
CloseSequenceTask(sequence)
```
