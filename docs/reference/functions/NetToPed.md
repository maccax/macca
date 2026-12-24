---
name: NetToPed
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetToPed

Gives the ped of a network ID.

```lua
NetToPed(id: integer): Ped
```

## Parameters

- `id` (integer): A network ID.

## Returns

The entity here, or 0 when it is not near enough.

## Notes

Client and server. The short name of NetworkGetEntityFromNetworkId. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server gave the number of a character
RegisterNetEvent('guards:here', function(id)
    local guard = NetToPed(id)
    if guard ~= 0 then print(GetEntityCoords(guard)) end
end)
```

See also: NetworkGetEntityFromNetworkId, NetworkGetNetworkIdFromEntity
