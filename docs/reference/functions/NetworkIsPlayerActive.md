---
name: NetworkIsPlayerActive
kind: function
category: PLAYER
status: stable
confidence: verified
---

# NetworkIsPlayerActive

Tells whether this player exists in your game right now.

```lua
NetworkIsPlayerActive(player: integer): boolean
```

## Parameters

- `player` (integer): A player index, from GetActivePlayers().

## Returns

true for you and for a player who is in your world.

## Notes

Client only.

## Example

```lua
if NetworkIsPlayerActive(player) then
    print(GetPlayerName(player))
end
```

See also: GetActivePlayers
