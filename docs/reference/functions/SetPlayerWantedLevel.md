---
name: SetPlayerWantedLevel
kind: function
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerWantedLevel

Sets the stars of the player.

```lua
SetPlayerWantedLevel(player: integer, level: integer): void
```

## Parameters

- `player` (integer): The player, PlayerId() for yourself.
- `level` (integer): Stars, from 0 to 6.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetPlayerWantedLevel(PlayerId(), 2)
```

See also: SetWantedLevelForPed, ClearPlayerWantedLevel
