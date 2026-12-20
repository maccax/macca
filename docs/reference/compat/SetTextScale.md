---
name: SetTextScale
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextScale

Sets the size of the next text.

```lua
SetTextScale(scale: number, size: number): void
```

## Parameters

- `scale` (number): Read and ignored.
- `size` (number): The size: 0.35 for a small text, 1.0 for a title.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. For the next text only: every setting goes back to normal after it. Seen in game on 20/12/2026.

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
