---
name: GetPlayerInvincible
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerInvincible

Tells whether the player is invincible.

```lua
GetPlayerInvincible(player: integer): boolean
```

## Parameters

- `player` (integer): The player, PlayerId() for yourself.

## Returns

true when they take no damage.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetPlayerInvincible(PlayerId()))
```

See also: SetPlayerInvincible
