---
name: AnimpostfxStopAll
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxStopAll

Stops every screen effect that plays, those of the game too.

```lua
AnimpostfxStopAll(): void
```

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026: called on the frames that follow, it puts out the tint the game lays over the picture when the player kills someone.

## Example

```lua
AnimpostfxStopAll()
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
