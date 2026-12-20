---
name: SetControlNormal
kind: function
category: PAD
status: stable
confidence: strong
---

# SetControlNormal

Pushes a control of the game in place of the player, for the next frame.

```lua
SetControlNormal(group: integer, control: integer, value: number): boolean
```

## Parameters

- `group` (integer): 0, 1 or 2: read and ignored.
- `control` (integer): A control of the previous game, from 0 to 360: see [controls-previous.md](../controls-previous.md).
- `value` (number): From 0 to 1, or -1 to 1 for an axis.

## Returns

true when the game takes it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetControlNormal(0, 71, 1.0) -- full throttle
```

See also: SetControlValueNextFrame
