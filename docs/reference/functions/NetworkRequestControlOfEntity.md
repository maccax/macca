---
name: NetworkRequestControlOfEntity
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkRequestControlOfEntity

Asks to simulate an entity that another player simulates.

```lua
NetworkRequestControlOfEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): An entity a script created with isNetwork.

## Returns

true when this player already simulates it. false: asked, try again at the next frame.

## Notes

Client only. Refused while another player drives the vehicle, or when the entity is too far to be seen here. Only for the entities of scripts: the traffic and the passers-by stay with the player who provides them. An object is never simulated: control means that your orders on it are shown to the others, wherever it is held. A character taken over stands still, waiting for your orders: the tasks and settings given in the other game do not travel.

## Example

```lua
local function takeControl(entity)
    local limit = GetGameTimer() + 2000
    while not NetworkRequestControlOfEntity(entity) do
        if GetGameTimer() > limit then return false end
        Wait(0)
    end
    return true
end
```

See also: NetworkHasControlOfEntity, NetworkGetEntityOwner
