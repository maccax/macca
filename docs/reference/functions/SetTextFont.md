---
name: SetTextFont
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextFont

Chooses the font of the next text.

```lua
SetTextFont(font: integer): void
```

## Parameters

- `font` (integer): 0 ordinary, 1 handwriting, 4 narrow, 7 heavy; 2 and 3, fixed width; the others look like 0 or 4.

## Returns

No return value.

## Notes

Client only. For the next text only: every setting goes back to normal after it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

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

See also: EndTextCommandDisplayText, SetTextFont, SetTextScale, SetTextColour, SetTextCentre
