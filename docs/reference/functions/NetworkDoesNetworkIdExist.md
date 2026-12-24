---
name: NetworkDoesNetworkIdExist
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkDoesNetworkIdExist

Tells whether an entity with this network ID is here.

```lua
NetworkDoesNetworkIdExist(networkId: integer): boolean
```

## Parameters

- `networkId` (integer): A network ID.

## Returns

true when the entity is in this game, or known to the server.

## Notes

Client and server.

## Example

```lua
-- client: the server gave the number of a car
RegisterNetEvent('garage:look', function(id)
    if NetworkDoesNetworkIdExist(id) then print(GetEntityCoords(NetworkGetEntityFromNetworkId(id))) end
end)
```

See also: NetworkGetEntityFromNetworkId
