---
name: ConfirmWarning
kind: function
category: PLAYER
status: stable
confidence: verified
---

# ConfirmWarning

Tells your team that the player has read a warning.

```lua
ConfirmWarning(id: integer): boolean
```

## Parameters

- `id` (integer): The number the `playerWarned` event gave.

## Returns

- `done` (boolean): false: this player got no warning under this number, or it is already confirmed.

## Notes

Client only. The server console then says that the player read it. A warning comes from the `warn` command or from the web console.

## Example

```lua
AddEventHandler('playerWarned', function(id, text)
    SendNUIMessage({ warning = text, id = id })
end)

-- only when the player closes it: the page of your server calls this
RegisterNUICallback('read', function(data, cb)
    ConfirmWarning(data.id)
    cb('ok')
end)
```

See also: GetPlayerLanguage
