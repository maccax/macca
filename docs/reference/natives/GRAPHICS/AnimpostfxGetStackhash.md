---
name: AnimpostfxGetStackhash
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AnimpostfxGetStackhash(tagHash))
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
