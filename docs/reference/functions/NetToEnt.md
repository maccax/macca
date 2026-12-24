---
name: NetToEnt
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetToEnt

Gives the entity of a network ID.

```lua
NetToEnt(id: integer): Entity
```

## Parameters

- `id` (integer): A network ID.

## Returns

The entity here, or 0 when it is not near enough.

## Notes

Client and server. The short name of NetworkGetEntityFromNetworkId. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server gave the number of something
RegisterNetEvent('world:look', function(id)
    local entity = NetToEnt(id)
    if entity ~= 0 then print(GetEntityCoords(entity)) end
end)
```

See also: NetworkGetEntityFromNetworkId, NetworkGetNetworkIdFromEntity
