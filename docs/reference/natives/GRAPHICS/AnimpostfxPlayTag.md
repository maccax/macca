---
name: AnimpostfxPlayTag
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxPlayTag(tagHash)
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength, AnimpostfxPreloadPostfxByStackhash
