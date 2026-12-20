---
name: SetPlayerControl
kind: function
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerControl

Takes the controls away from the player, or gives them back.

```lua
SetPlayerControl(player: integer, has: boolean, flags?: integer): void
```

## Parameters

- `player` (integer): The player, PlayerId() for yourself.
- `has` (boolean): false: the player no longer acts.
- `flags` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. Given back when the resource stops. The controls that exist only in the game stay on, as with DisableAllControlActions. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetPlayerControl(PlayerId(), false, 0)
Wait(3000)
SetPlayerControl(PlayerId(), true, 0)
```

See also: DisableAllControlActions, EnableControlAction
