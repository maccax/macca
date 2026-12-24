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
-- the players who are in my world now
for _, player in ipairs(GetActivePlayers()) do
    if NetworkIsPlayerActive(player) then print(GetPlayerName(player)) end
end
```

See also: GetActivePlayers
