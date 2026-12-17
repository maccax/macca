---
name: onResourceStop
kind: event
side: shared
cancellable: no
---

# onResourceStop

A resource is stopping. Its scripts still run during the event: save and clean up here (entities, blips, pages).

```lua
AddEventHandler('onResourceStop', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onResourceStop', function(resourceName)
    if resourceName == GetCurrentResourceName() then
        DeleteEntity(myVehicle)
    end
end)
```

## Notes

Followed by onServerResourceStop on the server, or onClientResourceStop on the player's side. What follows a Wait in a handler does not run: the resource is gone.
