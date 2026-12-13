---
name: AnimpostfxSetStrength
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxSetStrength

Changes the strength of an animated post-processing stack.

```lua
AnimpostfxSetStrength(stackHash: Hash, strength: number): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0xAFF9D39C, 0x96145F10, 0xD8B88C67, 0xBC36141C.
- `strength` (number): Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is unconfirmed. Observed values 0, 0.25, 1.

## Returns

No return value.

## Notes

Client only.

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxPreloadPostfxByStackhash
