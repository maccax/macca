---
name: SetScriptGfxAlign
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# SetScriptGfxAlign

Chooses the edge that rectangles, pictures and texts are placed from, until ResetScriptGfxAlign.

```lua
SetScriptGfxAlign(alignX: integer, alignY: integer): void
```

## Parameters

- `alignX` (integer): 76 (L) left, 82 (R) right, 67 (C) centre; anything else changes nothing.
- `alignY` (integer): 84 (T) top, 66 (B) bottom, 67 (C) centre.

## Returns

No return value.

## Notes

Client only. The whole screen is the safe zone. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetScriptGfxAlign(82, 66) -- bottom right
DrawRect(-0.1, -0.1, 0.2, 0.2, 0, 0, 0, 160)
ResetScriptGfxAlign()
```

See also: SetScriptGfxAlignParams, ResetScriptGfxAlign, GetScriptGfxAlignPosition
