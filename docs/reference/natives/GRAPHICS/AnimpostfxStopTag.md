---
name: AnimpostfxStopTag
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxStopTag

Stops the animated post-processing associated with a tag.

```lua
AnimpostfxStopTag(tagHash: Hash): void
```

## Parameters

- `tagHash` (Hash): 32-bit identifier of the animation tag used to select an effect stack.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxStopTag(tagHash)
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
