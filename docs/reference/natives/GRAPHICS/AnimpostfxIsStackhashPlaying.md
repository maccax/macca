---
name: AnimpostfxIsStackhashPlaying
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxIsStackhashPlaying

Checks whether the specified post-processing stack is playing.

```lua
AnimpostfxIsStackhashPlaying(stackHash: Hash): boolean
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0x5823444F, 0x6D417861, 0x9BFD2F56, 0x96145F10.

## Returns

True if the specified post-processing stack is playing.

## Notes

Client only. Seen in game on 22/12/2026: false for the name of an effect that is playing. It wants the number of a stack, not the name given to AnimpostfxPlayTag.

## Example

```lua
print(AnimpostfxIsStackhashPlaying(0x5823444F))
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxSetStrength, AnimpostfxPreloadPostfxByStackhash
