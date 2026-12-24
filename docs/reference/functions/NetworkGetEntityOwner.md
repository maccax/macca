---
name: NetworkGetEntityOwner
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkGetEntityOwner

Gives the player who simulates an entity.

```lua
NetworkGetEntityOwner(entity: Entity): integer
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

Client: the index of the player, as in GetActivePlayers. Server: their server ID. -1: no one.

## Notes

Client and server. It changes when that player leaves, walks away or hands it over: read it when you need it. A parked vehicle belongs to no one.

## Example

```lua
-- server: only the player who simulates this animal can make it eat
local function feed(animal)
    TriggerClientEvent('zoo:feed', NetworkGetEntityOwner(animal), NetworkGetNetworkIdFromEntity(animal))
end
```

See also: NetworkHasControlOfEntity, NetworkGetFirstEntityOwner
