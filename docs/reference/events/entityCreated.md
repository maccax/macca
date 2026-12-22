---
name: entityCreated
kind: event
side: server
cancellable: no
---

# entityCreated

An entity created by the script of a player now exists for everyone.

```lua
AddEventHandler('entityCreated', function(entity) end)
```

## Arguments

- `entity` (Entity)

## Example

```lua
AddEventHandler('entityCreated', function(entity)
    Entity(entity).state.level = 3
end)
```
