---
name: DisplayOnscreenKeyboard
kind: function
category: MISC
status: stable
confidence: verified
---

# DisplayOnscreenKeyboard

Asks the player for a text.

```lua
DisplayOnscreenKeyboard(p0: integer, title: string, p2: string, defaultText: string, concat1: string, concat2: string, concat3: string, maxLength: integer): void
```

## Parameters

- `p0` (integer): Read and ignored.
- `title` (string): A name given to AddTextEntry. Without a text of that name, Macca writes "Enter a text".
- `p2` (string): Read and ignored.
- `defaultText` (string): The text already written.
- `concat1` (string): Added to defaultText.
- `concat2` (string): Added to defaultText.
- `concat3` (string): Added to defaultText.
- `maxLength` (integer): Characters at most, up to 1,000.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Shown by Macca, in its own style, with the keyboard or with the pad: on the pad, the keys are on the screen. One at a time for all the resources: asking again replaces the one that is open. The player has no other control meanwhile. Seen in game on 20/12/2026.

## Example

```lua
AddTextEntry('FMMC_KEY_TIP1', 'Enter the amount')
DisplayOnscreenKeyboard(1, 'FMMC_KEY_TIP1', '', '', '', '', '', 8)
while UpdateOnscreenKeyboard() == 0 do Wait(0) end
local amount = tonumber(GetOnscreenKeyboardResult())
```

See also: UpdateOnscreenKeyboard, GetOnscreenKeyboardResult, CancelOnscreenKeyboard
