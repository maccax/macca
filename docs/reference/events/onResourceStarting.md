---
name: onResourceStarting
kind: event
side: shared
cancellable: yes
---

# onResourceStarting

A resource is about to start, before any of its scripts is loaded. Call CancelEvent() to refuse the start.

```lua
AddEventHandler('onResourceStarting', function(resourceName) end)
```

## Arguments

- `resourceName` (string)

## Example

```lua
AddEventHandler('onResourceStarting', function(resourceName)
    if resourceName == 'old-hud' then
        CancelEvent()
    end
end)
```

## Notes

Sent on the side where the resource starts: on the server for its server scripts, on each player for its client scripts.
