---
name: NetworkGetNetworkIdFromEntity
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetNetworkIdFromEntity

Gives the number of an entity that is the same on the server and for every player.

```lua
NetworkGetNetworkIdFromEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): A ped or a vehicle.

## Returns

The network ID, or 0 when the entity only exists in your game.

## Notes

Client and server. The number of an entity (like 3) is different in each game: send this one instead. An entity gets it a moment after its creation. Short names: VehToNet, PedToNet, ObjToNet. On the server, an entity and its network ID are the same number.

## Example

```lua
-- client: tell the server which car
TriggerServerEvent('garage:store', NetworkGetNetworkIdFromEntity(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: NetworkGetEntityFromNetworkId, NetworkDoesNetworkIdExist, Entity
