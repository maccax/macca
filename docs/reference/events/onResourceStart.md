---
name: onResourceStart
kind: event
side: shared
cancellable: no
---

# onResourceStart

A resource has started: all its scripts are loaded. Every resource of that side receives it: compare the name with GetCurrentResourceName().

```lua
AddEventHandler('onResourceStart', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onResourceStart', function(resourceName)
    if resourceName == GetCurrentResourceName() then
        print('ready')
    end
end)
```

## Notes

Followed by onServerResourceStart on the server, or onClientResourceStart on the player's side.
