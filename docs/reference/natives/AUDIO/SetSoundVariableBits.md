---
name: SetSoundVariableBits
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# SetSoundVariableBits

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- soundId: sound returned by CreateSound, from 0 to 99
-- parameterHash: hash of a parameter supported by this sound
-- valueBits: 32-bit word passed without numeric conversion
SetSoundVariableBits(soundId, parameterHash, valueBits)
```
