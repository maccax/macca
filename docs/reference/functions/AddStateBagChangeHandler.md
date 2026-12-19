---
name: AddStateBagChangeHandler
kind: function
category: EVENT
status: stable
confidence: verified
---

# AddStateBagChangeHandler

Calls a function each time a state changes.

```lua
AddStateBagChangeHandler(key: string?, stateName: string?, handler: function): integer
```

## Parameters

- `key` (string?): The key to watch; nil or '' for every key.
- `stateName` (string?): The state to watch: 'player:3', 'entity:16777223', 'global'; a name ending with ':' watches them all ('player:'); nil or '' for every state.
- `handler` (function): handler(stateName, key, value, source, replicated).

## Returns

A number for RemoveStateBagChangeHandler.

## Notes

Client and server. During the call the old value can still be read. Writing the same value again is not a change. source: the player who wrote it, 0 for the server.

## Example

```lua
AddStateBagChangeHandler('fuel', nil, function(stateName, key, value)
    local car = GetEntityFromStateBagName(stateName)
    if car ~= 0 then print(car, value) end
end)
```

See also: RemoveStateBagChangeHandler, Player, Entity
