---
name: AnimpostfxPlayTag
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxPlayTag

Starts animated post-processing associated with a tag.

```lua
AnimpostfxPlayTag(tagHash: Hash): void
```

## Parameters

- `tagHash` (Hash): 32-bit identifier of the animation tag used to select an effect stack. Examples include 0x5823444F, 0x96145F10, 0x6D417861, 0x9BFD2F56.

## Returns

No return value.

## Notes

Client only.

See also: AnimpostfxStopStackhashPostfx, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength, AnimpostfxPreloadPostfxByStackhash
