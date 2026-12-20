---
name: EndTextCommandGetNumberOfLinesForString
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandGetNumberOfLinesForString

Gives the lines a text takes between the edges of SetTextWrap.

```lua
EndTextCommandGetNumberOfLinesForString(x: number, y: number): integer
```

## Parameters

- `x` (number): Where the text would start.
- `y` (number): Read and ignored.

## Returns

The number of lines.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. GetTextScreenLineCount and EndTextCommandLineCount are the old names. Seen in game on 20/12/2026.

## Example

```lua
local lines = EndTextCommandGetNumberOfLinesForString(0.0, 0.0)
```

See also: BeginTextCommandGetNumberOfLinesForString
