---
name: DisableFrontendThisFrame
kind: function
category: HUD
status: stable
confidence: verified
---

# DisableFrontendThisFrame

Keeps the player from opening the pause menu of the game during this tick. Call it every tick for as long as you need it.

```lua
DisableFrontendThisFrame(): void
```

## Returns

No return value.

## Notes

Client only. A menu that is already open closes as usual. The key itself stays readable. To avoid the loop, use SetPauseMenuDisabled.

## Example

```lua
-- a menu of your own in place of the pause menu, during a race
local racing = true
CreateThread(function()
    while racing do
        DisableFrontendThisFrame()
        if IsControlJustPressed(2, 'input_frontend_pause') then print('my own menu') end
        Wait(0)
    end
end)
```

See also: SetPauseMenuDisabled, IsPauseMenuActive
