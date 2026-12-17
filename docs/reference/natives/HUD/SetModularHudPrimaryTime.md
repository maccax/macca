---
name: SetModularHudPrimaryTime
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPrimaryTime

Sets the main timer, at the bottom right. Update it each frame while it runs.

```lua
SetModularHudPrimaryTime(ms: integer): void
```

## Parameters

- `ms` (integer): The time shown, in milliseconds.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
local start = GetGameTimer()
CreateThread(function()
    while true do
        SetModularHudPrimaryTime(GetGameTimer() - start)
        Wait(0)
    end
end)
```

See also: SetModularHudPrimaryTimeVisible
