---
name: SetTextRenderId
kind: native
category: DRAW
status: experimental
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

Select the prior render target again when drawing is complete.

See also: DrawRectRt, DrawSpriteUv, DrawSpriteAlphaModeUv, DrawSpriteHash64Uv
