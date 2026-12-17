---
name: onServerResourceStart
kind: event
side: server
cancellable: no
---

# onServerResourceStart

A resource has started on the server. Same moment as onResourceStart.

```lua
AddEventHandler('onServerResourceStart', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onServerResourceStart', function(resourceName)
    print(resourceName .. ' started')
end)
```
