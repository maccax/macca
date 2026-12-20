---
name: EndTextCommandGetScreenWidthOfDisplayText
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandGetScreenWidthOfDisplayText

Gives the width of the text started by BeginTextCommandGetScreenWidthOfDisplayText.

```lua
EndTextCommandGetScreenWidthOfDisplayText(p0?: boolean): number
```

## Parameters

- `p0` (boolean): Read and ignored.

## Returns

The width, as a part of the screen.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Measured with the fonts of Macca. EndTextCommandGetWidth is the old name. Seen in game on 20/12/2026.

## Example

```lua
local width = EndTextCommandGetScreenWidthOfDisplayText(true)
```

See also: BeginTextCommandGetScreenWidthOfDisplayText
