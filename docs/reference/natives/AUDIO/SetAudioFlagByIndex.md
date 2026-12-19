---
name: SetAudioFlagByIndex
kind: native
category: AUDIO
status: experimental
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

Experimental client call.
