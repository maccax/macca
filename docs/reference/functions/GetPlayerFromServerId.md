---
name: GetPlayerFromServerId
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetPlayerFromServerId

Maps the local player's server ID back to a client index.

```lua
GetPlayerFromServerId(serverId: integer): integer
```

## Parameters

- `serverId` (integer): The number of a player on the server.

## Returns

Their index here, or -1 when they are not in your world.

## Notes

Client only.

## Example

```lua
local id = GetPlayerServerId(PlayerId())
print(GetPlayerFromServerId(id))
```

See also: GetPlayerServerId, PlayerId
