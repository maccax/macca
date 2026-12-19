---
name: GetPlayerName
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerName

Reads the local player name on the client or a connected player name on the server.

```lua
GetPlayerName(player: PlayerId): string?
```

## Parameters

- `player` (PlayerId): On the client, a player index, from GetActivePlayers(). On the server, their number, as a number or text.

## Returns

Name string, or nil if the player is unknown.

## Notes

Client and server.

## Example

```lua
if IsDuplicityVersion() then
    for _, id in ipairs(GetPlayers()) do print(GetPlayerName(id)) end
else
    print(GetPlayerName(PlayerId()))
end
```

See also: GetPlayers, GetPlayerFromIndex
