---
name: SetScriptGfxAlignParams
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# SetScriptGfxAlignParams

Adds an offset to what SetScriptGfxAlign places.

```lua
SetScriptGfxAlignParams(x: number, y: number, width: number, height: number): void
```

## Parameters

- `x` (number): Offset added to x.
- `y` (number): Offset added to y.
- `width` (number): Width used in place of the one drawn; 0 to keep it.
- `height` (number): The same for the height.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetScriptGfxAlign(76, 84)
SetScriptGfxAlignParams(0.0, 0.0, 0.0, 0.0)
```

See also: SetScriptGfxAlign, ResetScriptGfxAlign
