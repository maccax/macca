---
name: onClientResourceStop
kind: event
side: client
cancellable: no
---

# onClientResourceStop

A resource is stopping on the player's side. Same moment as onResourceStop.

```lua
AddEventHandler('onClientResourceStop', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onClientResourceStop', function(resourceName)
    if resourceName == GetCurrentResourceName() then
        SetHudComponentHidden(34, false)
    end
end)
```
