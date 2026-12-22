---
name: GetSequenceTaskCount
kind: native
category: TASK
status: stable
confidence: verified
---

# GetSequenceTaskCount

Counts recorded tasks in a sequence. Returns -1 for an invalid sequence.

```lua
GetSequenceTaskCount(sequenceId: integer): integer
```

## Parameters

- `sequenceId` (integer): Task sequence handle.

## Returns

Counts recorded tasks in a sequence. Returns -1 for an invalid sequence.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSequenceTaskCount(0))
```
