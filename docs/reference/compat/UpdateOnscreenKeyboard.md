---
name: UpdateOnscreenKeyboard
kind: function
category: MISC
status: stable
confidence: verified
---

# UpdateOnscreenKeyboard

Tells where the player is with the text asked by DisplayOnscreenKeyboard.

```lua
UpdateOnscreenKeyboard(): integer
```

## Returns

-1: nothing was asked yet; 0: the player is typing; 1: confirmed; 2: cancelled.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. The answer stays until the next text is asked. Seen in game on 20/12/2026.

## Example

```lua
AddTextEntry('FMMC_KEY_TIP1', 'Enter the amount')
DisplayOnscreenKeyboard(1, 'FMMC_KEY_TIP1', '', '', '', '', '', 8)
while UpdateOnscreenKeyboard() == 0 do Wait(0) end
local amount = tonumber(GetOnscreenKeyboardResult())
```

See also: DisplayOnscreenKeyboard, GetOnscreenKeyboardResult
