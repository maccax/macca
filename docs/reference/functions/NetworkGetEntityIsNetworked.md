---
name: NetworkGetEntityIsNetworked
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetEntityIsNetworked

Tells whether an entity is shared with the other players, or exists only in this game.

```lua
NetworkGetEntityIsNetworked(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

true when every player nearby can see it.

## Notes

Client only. True for the players, the shared traffic and passers-by, and what a script created with isNetwork.

## Example

```lua
-- the number of a car, when the other players have it too
local function sharedNumber(car)
    return NetworkGetEntityIsNetworked(car) and NetworkGetNetworkIdFromEntity(car) or nil
end
```

See also: NetworkRegisterEntityAsNetworked, NetworkGetNetworkIdFromEntity, CreatePed, CreateVehicle (layer)
