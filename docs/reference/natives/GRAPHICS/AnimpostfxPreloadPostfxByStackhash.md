---
name: AnimpostfxPreloadPostfxByStackhash
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxPreloadPostfxByStackhash

Requests preloading of the specified post-processing stack.

```lua
AnimpostfxPreloadPostfxByStackhash(stackHash: Hash): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0x96145F10, 0xF810C956, 0xACF4945B, 0xA31CD3C3.

## Returns

No return value.

## Notes

Client only.

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
