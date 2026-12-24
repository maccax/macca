---
name: NetToObj
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetToObj

Gives the object of a network ID.

```lua
NetToObj(id: integer): Entity
```

## Parameters

- `id` (integer): A network ID.

## Returns

The entity here, or 0 when it is not near enough.

## Notes

Client and server. The short name of NetworkGetEntityFromNetworkId. Seen in game on 20/12/2026.

## Example

```lua
-- client: the server gave the number of an object
RegisterNetEvent('props:here', function(id)
    local object = NetToObj(id)
    if object ~= 0 then print(GetEntityCoords(object)) end
end)
```

See also: NetworkGetEntityFromNetworkId, NetworkGetNetworkIdFromEntity
