---
name: SetVariableOnSound
kind: native
category: AUDIO
status: stable
confidence: verified
---

# SetVariableOnSound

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVariableOnSound(0, parameterHash, 1.0)
```
