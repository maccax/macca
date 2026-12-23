---
name: serverEntityCreated
kind: event
side: server
cancellable: no
---

# serverEntityCreated

A resource of the server has created an entity (CreateVehicle, CreatePed, CreateObject). Told at the next tick, once its creator holds its number.

```lua
AddEventHandler('serverEntityCreated', function(entity) end)
```

## Arguments

- `entity` (Entity)

## Example

```lua
AddEventHandler('serverEntityCreated', function(entity)
    print(GetEntityScript(entity), 'created', entity)
end)
```
