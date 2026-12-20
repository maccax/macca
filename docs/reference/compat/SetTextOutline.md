---
name: SetTextOutline
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextOutline

Draws a black edge around the next text.

```lua
SetTextOutline(): void
```

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. For the next text only: every setting goes back to normal after it. Seen in game on 20/12/2026.

## Example

```lua
SetTextOutline()
```

See also: SetTextDropShadow
