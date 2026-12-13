---
name: AnimpostfxIsPreloadingByStackhash
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxIsPreloadingByStackhash

Checks whether a post-processing stack is being preloaded.

```lua
AnimpostfxIsPreloadingByStackhash(stackHash: Hash): boolean
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack.

## Returns

True if a post-processing stack is being preloaded.

## Notes

Client only.

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
