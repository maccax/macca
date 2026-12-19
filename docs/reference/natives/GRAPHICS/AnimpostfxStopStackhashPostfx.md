---
name: AnimpostfxStopStackhashPostfx
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxStopStackhashPostfx

Stops the post-processing stack identified by its hash.

```lua
AnimpostfxStopStackhashPostfx(stackHash: Hash): void
```

## Parameters

- `stackHash` (Hash): 32-bit identifier of the post-processing stack. Examples include 0x5823444F, 0x96145F10, 0xD8B88C67, 0xBC36141C.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxStopStackhashPostfx(stackHash)
```

See also: AnimpostfxPlayTag, AnimpostfxIsStackhashPlaying, AnimpostfxSetStrength, AnimpostfxPreloadPostfxByStackhash
