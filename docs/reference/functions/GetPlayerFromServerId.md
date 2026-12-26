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

Client only. A player too far away to be in your world gives -1, and for GetPlayerPed -1 is you: test it first, or what was meant for them happens to you.

## Example

```lua
local id = GetPlayerServerId(PlayerId())
print(GetPlayerFromServerId(id))

-- Another player: they may be out of your world.
RegisterNetEvent('whereIs', function(serverId)
    local player = GetPlayerFromServerId(serverId)
    if player == -1 then return print('too far away') end
    print(GetEntityCoords(GetPlayerPed(player)))
end)
```

See also: GetPlayerServerId, PlayerId
