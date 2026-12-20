---
name: IsControlEnabled
kind: function
category: PAD
status: stable
confidence: strong
---

# IsControlEnabled

Tells whether a control is on.

```lua
IsControlEnabled(group: integer, control: integer): boolean
```

## Parameters

- `group` (integer): 0, 1 or 2: read and ignored.
- `control` (integer): A control of the previous game, from 0 to 360: see [controls-previous.md](../controls-previous.md).

## Returns

false when a script cut it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsControlEnabled(0, 38))
```

See also: DisableControlAction
