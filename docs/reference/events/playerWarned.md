---
name: playerWarned
kind: event
side: client
cancellable: no
---

# playerWarned

Your team warns this player: the `warn` command, or the web console. Macca shows nothing itself: show the text, and call ConfirmWarning(id) once the player has read it. The `macca-example-notices` resource is one to copy.

```lua
AddEventHandler('playerWarned', function(id, text) end)
```

## Arguments

- `id` (integer)
- `text` (string)

## Example

```lua
AddEventHandler('playerWarned', function(id, text)
    SendNUIMessage({ warning = text, id = id })
end)

-- the page calls this once the player has closed it
RegisterNUICallback('read', function(data, cb)
    ConfirmWarning(data.id)
    cb('ok')
end)
```

## Notes

Your team relies on it: let the player close it themselves, with a key they hold for example. When no resource of your server listens to it, the server console says that the player saw nothing. Read means that the game of the player said so: somebody who changes the scripts on their own PC can say it without looking.
