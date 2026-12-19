---
name: AnimpostfxPlayTagWithMode
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxPlayTagWithMode

Plays the visual effect associated with a tag using a supplied mode.

```lua
AnimpostfxPlayTagWithMode(tagHash: Hash, mode: integer): void
```

## Parameters

- `tagHash` (Hash): Key of the effect tag to play.
- `mode` (integer): Playback selector, zero for the simple command path.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxPlayTagWithMode(tagHash, 0)
```
