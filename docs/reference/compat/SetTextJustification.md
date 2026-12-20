---
name: SetTextJustification
kind: function
category: HUD
status: stable
confidence: strong
---

# SetTextJustification

Chooses the side the next text leans on.

```lua
SetTextJustification(side: integer): void
```

## Parameters

- `side` (integer): 0 centred, 1 left, 2 right.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. For the next text only: every setting goes back to normal after it. Built from natives that work in game; not tried on its own.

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
