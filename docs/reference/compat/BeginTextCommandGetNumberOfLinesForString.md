---
name: BeginTextCommandGetNumberOfLinesForString
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandGetNumberOfLinesForString

Starts counting the lines of a text.

```lua
BeginTextCommandGetNumberOfLinesForString(label: string): void
```

## Parameters

- `label` (string): STRING, a name given to AddTextEntry, or a label of the game.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. BeginTextCommandLineCount is the old name. Seen in game on 20/12/2026.

## Example

```lua
SetTextScale(0.0, 0.35)
SetTextWrap(0.0, 0.2)
BeginTextCommandGetNumberOfLinesForString('STRING')
AddTextComponentSubstringPlayerName(description)
local lines = EndTextCommandGetNumberOfLinesForString(0.0, 0.0)
```

See also: EndTextCommandGetNumberOfLinesForString, SetTextWrap
