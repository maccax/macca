---
name: SetScriptGfxDrawOrder
kind: native
category: DRAW
status: experimental
confidence: strong
---

# SetScriptGfxDrawOrder

Selects the drawing layer for subsequent script graphics.

```lua
SetScriptGfxDrawOrder(order: integer): void
```

## Parameters

- `order` (integer): Drawing layer index in the inclusive range 0 to 11.

## Returns

No return value.

## Notes

Client only.

See also: DrawRectRt, DrawSpriteUv, SetTextRenderId, DrawSpriteAlphaModeUv
