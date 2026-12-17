---
name: onClientResourceStart
kind: event
side: client
cancellable: no
---

# onClientResourceStart

A resource has started on the player's side. Same moment as onResourceStart.

```lua
AddEventHandler('onClientResourceStart', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onClientResourceStart', function(resourceName)
    if resourceName == GetCurrentResourceName() then
        TriggerServerEvent('myres:ready')
    end
end)
```
