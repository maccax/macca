---
name: GetPlayerEndpoint
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerEndpoint

Gives the IP address of a player.

```lua
GetPlayerEndpoint(serverId: PlayerId): string?
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

Their IP address, without the port, or nil when they are not connected.

## Notes

Server only. It answers from playerConnecting on. An address changes and can be shared: to recognise a player, use their macca: identifier (GetPlayerIdentifierByType).

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(GetPlayerEndpoint(id)) end
```

See also: GetPlayerName
