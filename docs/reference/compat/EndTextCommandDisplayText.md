---
name: EndTextCommandDisplayText
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandDisplayText

Draws the text, for this frame.

```lua
EndTextCommandDisplayText(x: number, y: number): void
```

## Parameters

- `x` (number): Across the screen, from 0 (left) to 1 (right).
- `y` (number): Down the screen, from 0 (top) to 1 (bottom).

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. To call at every frame. A text that does not change costs almost nothing. 256 texts at most per frame, all resources together. Seen in game on 20/12/2026.

## Example

```lua
CreateThread(function()
    while true do
        SetTextFont(4)
        SetTextScale(0.0, 0.5)
        SetTextCentre(true)
        BeginTextCommandDisplayText('STRING')
        AddTextComponentSubstringPlayerName('Hello ~g~everyone')
        EndTextCommandDisplayText(0.5, 0.9)
        Wait(0)
    end
end)
```

See also: BeginTextCommandDisplayText, SetDrawOrigin
