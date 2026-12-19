---
name: SetAudioFlagByIndex
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetAudioFlagByIndex

Changes a numbered switch on the audio service. Unsigned selectors of 85 or more bypass the update.

```lua
SetAudioFlagByIndex(flagIndex: uint32, enabled: boolean): void
```

## Parameters

- `flagIndex` (uint32): Audio flag index from zero through eighty-four.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAudioFlagByIndex(0, true)
```
