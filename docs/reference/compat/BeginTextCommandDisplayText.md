---
name: BeginTextCommandDisplayText
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandDisplayText

Starts a text to draw.

```lua
BeginTextCommandDisplayText(label: string): void
```

## Parameters

- `label` (string): STRING for a free text, or a key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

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

See also: EndTextCommandDisplayText, AddTextComponentSubstringPlayerName
