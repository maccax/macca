---
name: SetTextRenderId
kind: native
category: DRAW
status: stable
confidence: strong
---

# SetTextRenderId

Selects the render target for subsequent text draws.

```lua
SetTextRenderId(renderId: integer): void
```

## Parameters

- `renderId` (integer): Identifier of the render surface for subsequent text.

## Returns

No return value.

## Notes

Client only. Select the prior render target again when drawing is complete. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTextRenderId(0)
```

See also: DrawRectRt, DrawSpriteUv, DrawSpriteAlphaModeUv, DrawSpriteHash64Uv
