---
name: GetOnscreenKeyboardResult
kind: function
category: MISC
status: stable
confidence: verified
---

# GetOnscreenKeyboardResult

Gives what the player wrote.

```lua
GetOnscreenKeyboardResult(): string?
```

## Returns

The text, or nil when the player is still typing or cancelled.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

## Example

```lua
AddTextEntry('FMMC_KEY_TIP1', 'Enter the amount')
DisplayOnscreenKeyboard(1, 'FMMC_KEY_TIP1', '', '', '', '', '', 8)
while UpdateOnscreenKeyboard() == 0 do Wait(0) end
local amount = tonumber(GetOnscreenKeyboardResult())
```

See also: DisplayOnscreenKeyboard, UpdateOnscreenKeyboard
