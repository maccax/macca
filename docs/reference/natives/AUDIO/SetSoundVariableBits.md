---
name: SetSoundVariableBits
kind: native
category: AUDIO
status: stable
confidence: verified
---

# SetSoundVariableBits

Passes the raw 32-bit representation of a sound variable.

```lua
SetSoundVariableBits(soundId: integer, parameterHash: Hash, valueBits: integer): void
```

## Parameters

- `soundId` (integer): Sound returned by CreateSound, from 0 to 99.
- `parameterHash` (Hash): Hash of a parameter supported by this sound.
- `valueBits` (integer): 32-bit word passed without numeric conversion.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSoundVariableBits(0, parameterHash, 0)
```
