---
name: SetVariableOnSound
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# SetVariableOnSound

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a floating-point variable on a sound instance.

```lua
SetVariableOnSound(soundId: integer, parameterHash: Hash, value: number): void
```

## Parameters

- `soundId` (integer): Sound returned by CreateSound, from 0 to 99.
- `parameterHash` (Hash): Hash of a parameter supported by this sound.
- `value` (number): Floating-point value accepted by the parameter.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- soundId: sound returned by CreateSound, from 0 to 99
-- parameterHash: hash of a parameter supported by this sound
SetVariableOnSound(soundId, parameterHash, 1.0)
```
