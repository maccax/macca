---
name: NetworkRegisterEntityAsNetworked
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkRegisterEntityAsNetworked

Shows every player an entity that existed only in this game.

```lua
NetworkRegisterEntityAsNetworked(entity: Entity): void
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object your script created for this player only.

## Notes

Client only. Same rules as CreatePed with isNetwork: the server gives it a network ID a moment later, or refuses it, and it then stays in this game only.

## Example

```lua
-- this car was in my game only: now every player sees it
local function share(car)
    NetworkRegisterEntityAsNetworked(car)
    local limit = GetGameTimer() + 3000
    while not NetworkGetEntityIsNetworked(car) and GetGameTimer() < limit do Wait(50) end
    return NetworkGetEntityIsNetworked(car)
end
```

See also: NetworkGetEntityIsNetworked, CreatePed, CreateVehicle (layer)
