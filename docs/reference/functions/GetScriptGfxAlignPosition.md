---
name: GetScriptGfxAlignPosition
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# GetScriptGfxAlignPosition

Gives a position once SetScriptGfxAlign is applied.

```lua
GetScriptGfxAlignPosition(x: number, y: number): (number, number)
```

## Parameters

- `x` (number): From 0 to 1.
- `y` (number): From 0 to 1.

## Returns

Where this point falls on the screen.

## Notes

Client only. GetScriptGfxPosition is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local x, y = GetScriptGfxAlignPosition(0.0, 0.0)
```

See also: SetScriptGfxAlign
