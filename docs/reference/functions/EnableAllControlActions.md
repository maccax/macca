---
name: EnableAllControlActions
kind: function
category: PAD
status: stable
confidence: strong
---

# EnableAllControlActions

Gives back every control cut by a script.

```lua
EnableAllControlActions(group?: integer): void
```

## Parameters

- `group` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
EnableAllControlActions(0)
```

See also: DisableAllControlActions, DisableControlAction
