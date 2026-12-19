---
name: NetworkGetEntityFromNetworkId
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetEntityFromNetworkId

Finds the entity that has a network ID.

```lua
NetworkGetEntityFromNetworkId(networkId: integer): Entity
```

## Parameters

- `networkId` (integer): A number given by NetworkGetNetworkIdFromEntity.

## Returns

The entity in this game, or 0 when it is not in your world.

## Notes

Client and server. Short names: NetToVeh, NetToPed, NetToObj, NetToEnt.

## Example

```lua
-- client: the server sent the number of a car
RegisterNetEvent('garage:blink', function(networkId)
    local car = NetworkGetEntityFromNetworkId(networkId)
    if car ~= 0 then print('here', car) end
end)
```

See also: NetworkGetNetworkIdFromEntity, NetworkDoesNetworkIdExist
