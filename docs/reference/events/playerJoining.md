---
name: playerJoining
kind: event
side: server
cancellable: no
---

# playerJoining

A player has joined. The replicated convars, the global state and the running resources have already been sent to them. source is the player's number; the argument is the same number, as a string.

```lua
AddEventHandler('playerJoining', function(playerId) end)
```

## Arguments

- `playerId` (string)

## Example

```lua
AddEventHandler('playerJoining', function()
    local player = source
    print(GetPlayerName(player) .. ' joined')
end)
```
