---
name: AnimpostfxSetStrength
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxSetStrength

Changes the strength of an animated post-processing stack.

```lua
AnimpostfxSetStrength(stackHash: Hash, strength: number): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0xAFF9D39C, 0x96145F10, 0xD8B88C67, 0xBC36141C.
- `strength` (number): Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is not confirmed yet. Seen in the game: 0, 0.25, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxSetStrength(stackHash, 1.0)
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxPreloadPostfxByStackhash
