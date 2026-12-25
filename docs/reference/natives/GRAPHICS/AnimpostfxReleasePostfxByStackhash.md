---
name: AnimpostfxReleasePostfxByStackhash
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AnimpostfxReleasePostfxByStackhash

Requests release of a preloaded stack of visual effects.

```lua
AnimpostfxReleasePostfxByStackhash(stackHash: Hash): void
```

## Parameters

- `stackHash` (Hash): Hash of the preloaded effect stack.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stackHash: hash of the preloaded effect stack
AnimpostfxReleasePostfxByStackhash(stackHash)
```
