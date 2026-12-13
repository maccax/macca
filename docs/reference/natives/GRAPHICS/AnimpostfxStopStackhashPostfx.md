---
name: AnimpostfxStopStackhashPostfx
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxStopStackhashPostfx

Stops the post-processing stack identified by its hash.

```lua
AnimpostfxStopStackhashPostfx(stackHash: Hash): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0x5823444F, 0x96145F10, 0xD8B88C67, 0xBC36141C.

## Returns

No return value.

## Notes

Client only.

See also: AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength, AnimpostfxPreloadPostfxByStackhash
