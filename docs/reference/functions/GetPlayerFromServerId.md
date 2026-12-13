---
name: GetPlayerFromServerId
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetPlayerFromServerId

Maps the local player’s server ID back to a client index.

```lua
GetPlayerFromServerId(serverId: integer): integer
```

## Parameters

- `serverId` (integer): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

Local player index for a matching nonzero ID, otherwise −1.

## Notes

Client only.

## Example

```lua
local id = GetPlayerServerId(PlayerId())
print(GetPlayerFromServerId(id))
```

See also: GetPlayerServerId, PlayerId
