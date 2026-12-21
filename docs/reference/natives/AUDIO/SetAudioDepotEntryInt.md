---
name: SetAudioDepotEntryInt
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetAudioDepotEntryInt

Sets an integer parameter on a compatible audio entry. Unknown keys may be ignored.

```lua
SetAudioDepotEntryInt(audioEntry: uint32, parameterHash: Hash, value: integer): void
```

## Parameters

- `audioEntry` (uint32): Reserved audio entry index from 0 to 31.
- `parameterHash` (Hash): Hash of a parameter supported by the entry type.
- `value` (integer): New integer value.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAudioDepotEntryInt(0, parameterHash, 0)
```
