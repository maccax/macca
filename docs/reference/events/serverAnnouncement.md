---
name: serverAnnouncement
kind: event
side: client
cancellable: no
---

# serverAnnouncement

The server says something to every player: the `announce` command, the web console, or a planned restart. Macca shows nothing itself: show it your own way. The `macca-example-notices` resource is one to copy.

```lua
AddEventHandler('serverAnnouncement', function(kind, text, minutes) end)
```

## Arguments

- `kind` (string)
- `text` (string)
- `minutes` (integer)

## Example

```lua
AddEventHandler('serverAnnouncement', function(kind, text, minutes)
    if kind == 'restart' then
        text = ('Restart in %d min'):format(minutes)
    end
    SendNUIMessage({ announce = text })
end)
```

## Notes

kind is 'announce', or 'restart' with an empty text and minutes at 15, 5 or 1. When no resource of your server listens to it, the players see nothing, and the server console says so, once.
