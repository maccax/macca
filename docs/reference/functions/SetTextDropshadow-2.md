---
name: SetTextDropshadow
kind: function
category: HUD
status: stable
confidence: strong
---

# SetTextDropshadow

Gives the next text a shadow.

```lua
SetTextDropshadow(distance: integer): void
```

## Parameters

- `distance` (integer): 0: no shadow.

## Returns

No return value.

## Notes

Client only. The colour given after it is read and ignored. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetTextDropshadow(1, 0, 0, 0, 255)
```

See also: SetTextDropShadow
