---
name: IsPauseMenuActive
kind: function
category: HUD
status: stable
confidence: verified
---

# IsPauseMenuActive

Tells whether the player has opened the pause menu: hide your interface, keep your own menu closed.

```lua
IsPauseMenuActive(): boolean
```

## Returns

true while the pause menu of the game is open.

## Notes

Client only. It changes about a third of a second after the key. The weapon wheel does not count. Checked in game on 19/12/2026.

## Example

```lua
CreateThread(function()
    local open = false
    while true do
        local now = IsPauseMenuActive()
        if now ~= open then
            open = now
            SendNUIMessage({ action = 'visible', value = not open })
        end
        Wait(200)
    end
end)
```

See also: DisplayRadar, SetHudComponentHidden
