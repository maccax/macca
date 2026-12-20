---
name: DrawText
kind: function
category: HUD
status: stable
confidence: verified
---

# DrawText

The old name of EndTextCommandDisplayText.

```lua
DrawText(x: number, y: number): void
```

## Parameters

- `x` (number): Across the screen, from 0 (left) to 1 (right).
- `y` (number): Down the screen, from 0 (top) to 1 (bottom).

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

## Example

```lua
DrawText(0.5, 0.9)
```

See also: EndTextCommandDisplayText
