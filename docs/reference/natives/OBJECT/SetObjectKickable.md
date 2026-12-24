---
name: SetObjectKickable
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectKickable

Controls whether the object can be kicked.

```lua
SetObjectKickable(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a ball to kick
local function playable(ball)
    SetObjectKickable(ball, true)
end
```
