---
name: AnimpostfxSetPotency
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxSetPotency

Sets one potency channel on an animated post-processing stack.

```lua
AnimpostfxSetPotency(stackHash: Hash, channel: integer, potency: number): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack.
- `channel` (integer): Index of the potency channel within the specified stack. Seen in the game: 0, 1, 2.
- `potency` (number): New channel value. Its range depends on the effect and is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxSetPotency(stackHash, 0, 1.0)
```

See also: AnimpostfxStopStackhashPostfx, AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength
