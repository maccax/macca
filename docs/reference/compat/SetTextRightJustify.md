---
name: SetTextRightJustify
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextRightJustify

Makes the next text end at the right edge.

```lua
SetTextRightJustify(right: boolean): void
```

## Parameters

- `right` (boolean): true: ends at the right edge of SetTextWrap.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. For the next text only: every setting goes back to normal after it. Seen in game on 20/12/2026.

## Example

```lua
SetTextRightJustify(true)
SetTextWrap(0.0, 0.95)
```

See also: SetTextWrap
