---
name: GetActivePlayers
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetActivePlayers

Lists the players you can see: yourself and those close enough to exist in your game.

```lua
GetActivePlayers(): {integer}
```

## Returns

The player indexes: yours first (0), then the other players who are in your world.

## Notes

Client only. The index of another player is their number on the server. For everyone on the server, ask the server: GetPlayers().

## Example

```lua
for _, player in ipairs(GetActivePlayers()) do
    local ped = GetPlayerPed(player)
    print(GetPlayerName(player), #(GetEntityCoords(ped) - GetEntityCoords(PlayerPedId())))
end
```

See also: GetPlayerPed, GetPlayerName, GetPlayerServerId
