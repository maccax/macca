---
name: BeginTextCommandGetScreenWidthOfDisplayText
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandGetScreenWidthOfDisplayText

Starts the measure of a text. Set its font and size, add its words, then call EndTextCommandGetScreenWidthOfDisplayText.

```lua
BeginTextCommandGetScreenWidthOfDisplayText(label: string): void
```

## Parameters

- `label` (string): STRING, a name given to AddTextEntry, or a label of the game.

## Returns

No return value.

## Notes

Client only. BeginTextCommandWidth and BeginTextCommandGetWidth are the old names. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetTextFont(0)
SetTextScale(0.0, 0.4)
BeginTextCommandGetScreenWidthOfDisplayText('STRING')
AddTextComponentSubstringPlayerName('Garage')
local width = EndTextCommandGetScreenWidthOfDisplayText(true)
```

See also: EndTextCommandGetScreenWidthOfDisplayText
