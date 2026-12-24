---
name: GetEntityScript
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityScript

Gives the resource whose script created an entity for every player.

```lua
GetEntityScript(entity: Entity): string?
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

The name of the resource, or nil.

## Notes

Client and server. nil for the traffic, the passers-by and the players, and for an entity that exists only in this game.

## Example

```lua
-- did this resource create it?
local function isOurs(entity)
    return GetEntityScript(entity) == GetCurrentResourceName()
end
```

See also: NetworkHasControlOfEntity, NetworkGetFirstEntityOwner
