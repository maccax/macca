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

Client only. Seen in game on 23/12/2026: 0 for the name of an effect, for example Player_PedKill. What it expects is not known yet.

## Example

```lua
print(AnimpostfxGetStackhash('Player_BulletTime'))
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
