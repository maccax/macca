---
name: AnimpostfxReleasePostfxByStackhash
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AnimpostfxReleasePostfxByStackhash(stackHash)
```
