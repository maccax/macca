---
name: GetEntityFromStateBagName
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityFromStateBagName

Finds the entity of a state.

```lua
GetEntityFromStateBagName(stateName: string): Entity
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.

## Returns

The entity, or 0 when it is not in your world.

## Notes

Client and server.

## Example

```lua
AddStateBagChangeHandler('fuel', 'entity:', function(stateName, key, value)
    local car = GetEntityFromStateBagName(stateName)
    if car ~= 0 then print(car, value) end
end)
```

See also: GetPlayerFromStateBagName, AddStateBagChangeHandler
