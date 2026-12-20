---
name: BeginTextCommandDisplayHelp
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandDisplayHelp

Starts a help text.

```lua
BeginTextCommandDisplayHelp(label: string): void
```

## Parameters

- `label` (string): STRING for a free text, or a key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
CreateThread(function()
    while true do
        BeginTextCommandDisplayHelp('STRING')
        AddTextComponentSubstringPlayerName('Press ~INPUT_CONTEXT~ to open the garage')
        EndTextCommandDisplayHelp(0, false, true, -1)
        if IsControlJustPressed(0, 38) then print('open') end
        Wait(0)
    end
end)
```

See also: EndTextCommandDisplayHelp
