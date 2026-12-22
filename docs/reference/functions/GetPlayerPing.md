---
name: GetPlayerPing
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPing

Gives the latency of a player.

```lua
GetPlayerPing(playerId: integer|string): integer
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.

## Returns

The round trip of the network to this player, in milliseconds, 1 at least; 0 when it is not known (a player who is not connected or is coming back, a game without a server).

## Notes

Server only.

## Example

```lua
for _, id in ipairs(GetPlayers()) do print(GetPlayerName(id), GetPlayerPing(id)) end
```

See also: GetPlayerName, GetPlayers
