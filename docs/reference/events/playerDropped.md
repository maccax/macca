---
name: playerDropped
kind: event
side: server
cancellable: no
---

# playerDropped

A player has left: they quit, were kicked or banned, or their connection was not back within network_resumeSeconds. source is the player's number; their character can still be read during the event.

```lua
AddEventHandler('playerDropped', function(reason) end)
```

## Arguments

- `reason` (string)

## Example

```lua
AddEventHandler('playerDropped', function(reason)
    print(('player %d left: %s'):format(source, reason))
end)
```
