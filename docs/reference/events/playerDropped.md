---
name: playerDropped
kind: event
side: server
cancellable: no
---

# playerDropped

A player has left: they quit, were kicked or banned, lost their connection, or the server stops. source is the player's number; their character can still be read during the event.

```lua
AddEventHandler('playerDropped', function(reason, resourceName, clientDropReason) end)
```

## Arguments

- `reason` (string)
- `resourceName` (string)
- `clientDropReason` (integer)

## Example

```lua
AddEventHandler('playerDropped', function(reason, resourceName, clientDropReason)
    if clientDropReason == 5 then
        print(('%s lost their connection: %s'):format(GetPlayerName(source), reason))
    end
end)
```

## Notes

resourceName is the resource that called DropPlayer, empty otherwise. clientDropReason: 1 a resource (DropPlayer), 2 they left, 3 the server (kick, ban, an unreadable message), 5 their connection or their game went down, 7 the server stops. A lost connection is first waited for, network_resumeSeconds; a game that crashes is known at once.
