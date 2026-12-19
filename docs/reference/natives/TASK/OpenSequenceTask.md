---
name: OpenSequenceTask
kind: native
category: TASK
status: stable
confidence: verified
---

# OpenSequenceTask

Begins recording a sequence and writes its ID to the supplied output.

```lua
OpenSequenceTask(): integer
```

## Returns

- `sequenceOut` (integer): ID of the new sequence.

## Notes

Client only. The function returns no value. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local sequenceOut = OpenSequenceTask()
print(sequenceOut)
```
