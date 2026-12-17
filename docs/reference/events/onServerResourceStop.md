---
name: onServerResourceStop
kind: event
side: server
cancellable: no
---

# onServerResourceStop

A resource is stopping on the server. Same moment as onResourceStop.

```lua
AddEventHandler('onServerResourceStop', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onServerResourceStop', function(resourceName)
    print(resourceName .. ' stopped')
end)
```
