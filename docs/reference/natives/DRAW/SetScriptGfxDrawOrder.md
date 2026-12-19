---
name: SetScriptGfxDrawOrder
kind: native
category: DRAW
status: stable
confidence: strong
---

# SetScriptGfxDrawOrder

Selects the drawing layer for subsequent script graphics.

```lua
SetScriptGfxDrawOrder(order: integer): void
```

## Parameters

- `order` (integer): Drawing layer index in the inclusive range 0-11.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptGfxDrawOrder(0)
```

See also: DrawRectRt, DrawSpriteUv, SetTextRenderId, DrawSpriteAlphaModeUv
