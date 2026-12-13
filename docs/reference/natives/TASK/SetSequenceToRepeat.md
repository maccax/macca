---
name: SetSequenceToRepeat
kind: native
category: TASK
status: experimental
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

Client only. Requires the owning script VM and access to VM calls. The current open sequence accepts four modes, encoded in the low two bits. Their individual repeat behaviours are unconfirmed.
