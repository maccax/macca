---
name: SetPlayerInvincible
kind: function
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerInvincible

Makes the player invincible, or not any more.

```lua
SetPlayerInvincible(player: integer, invincible: boolean): void
```

## Parameters

- `player` (integer): The player, PlayerId() for yourself.
- `invincible` (boolean): true: no damage.

## Returns

No return value.

## Notes

Client only. Goes with the ped: call it again after SetPlayerModel. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetPlayerInvincible(PlayerId(), true)
```

See also: GetPlayerInvincible, SetEntityInvincible
