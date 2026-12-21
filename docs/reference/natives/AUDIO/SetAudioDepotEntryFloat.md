---
name: SetAudioDepotEntryFloat
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetAudioDepotEntryFloat

Sets a floating-point parameter on a compatible audio entry. Supported parameters depend on its type.

```lua
SetAudioDepotEntryFloat(audioEntry: uint32, parameterHash: Hash, value: number): void
```

## Parameters

- `audioEntry` (uint32): Reserved audio entry index from 0 to 31.
- `parameterHash` (Hash): Hash of a parameter supported by the entry type.
- `value` (number): Floating-point parameter value.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAudioDepotEntryFloat(0, parameterHash, 1.0)
```
