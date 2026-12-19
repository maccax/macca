---
name: AnimpostfxIsPreloadingByStackhash
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AnimpostfxIsPreloadingByStackhash(stackHash))
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
