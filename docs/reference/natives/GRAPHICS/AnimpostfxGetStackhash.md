---
name: AnimpostfxGetStackhash
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxGetStackhash

Resolves an animated post-processing tag to a stack hash.

```lua
AnimpostfxGetStackhash(tagHash: Hash): Hash
```

## Parameters

- `tagHash` (Hash): 32-bit identifier of the animation tag used to select an effect stack.

## Returns

32-bit stack identifier selected for the tag, or 0 if none is available.

## Notes

Client only.

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
