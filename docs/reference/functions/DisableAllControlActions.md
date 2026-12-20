---
name: DisableAllControlActions
kind: function
category: PAD
status: stable
confidence: strong
---

# DisableAllControlActions

Cuts every control of the previous game for this frame, for the scripts and for the game.

```lua
DisableAllControlActions(group: integer): void
```

## Parameters

- `group` (integer): 0, 1 or 2: read and ignored.

## Returns

No return value.

## Notes

Client only. To call at every frame. The controls that exist only in the game stay on: cut them one by one with DisableControlAction. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
DisableAllControlActions(0)
EnableControlAction(0, 1, true) -- look around
EnableControlAction(0, 2, true)
```

See also: DisableControlAction, EnableControlAction
