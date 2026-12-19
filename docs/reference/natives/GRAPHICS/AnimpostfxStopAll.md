---
name: AnimpostfxStopAll
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxStopAll

Stops all animated post-processing effects.

```lua
AnimpostfxStopAll(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxStopAll()
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
