---
name: AddTextComponentSubstringPlayerName
kind: function
category: HUD
status: stable
confidence: verified
---

# AddTextComponentSubstringPlayerName

Adds any text to the one being made.

```lua
AddTextComponentSubstringPlayerName(text: string): void
```

## Parameters

- `text` (string): The text. ~r~ ~g~ ~b~ ~y~ ~p~ ~o~ ~c~ colour it, ~s~ goes back, ~n~ starts a new line, ~h~ makes it bold, ~INPUT_CONTEXT~ shows the key.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. 1,000 letters at most on the screen. Seen in game on 20/12/2026.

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

See also: BeginTextCommandDisplayText, AddTextComponentInteger
