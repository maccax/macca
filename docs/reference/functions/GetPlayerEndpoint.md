---
name: GetPlayerEndpoint
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerEndpoint

Reads the endpoint currently supplied for a known player.

```lua
GetPlayerEndpoint(serverId: PlayerId): string?
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

The loopback address for a known player, otherwise nil.

## Notes

Server only.

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(GetPlayerEndpoint(id)) end
```

See also: GetPlayerName
