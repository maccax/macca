---
name: SetTextWrap
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextWrap

Sets the edges of the next text.

```lua
SetTextWrap(left: number, right: number): void
```

## Parameters

- `left` (number): The left edge, from 0 to 1.
- `right` (number): The right edge, from 0 to 1: the text goes to the next line there.

## Returns

No return value.

## Notes

Client only. For the next text only: every setting goes back to normal after it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetTextWrap(0.05, 0.30)
```

See also: SetTextRightJustify
