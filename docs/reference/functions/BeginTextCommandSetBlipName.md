---
name: BeginTextCommandSetBlipName
kind: function
category: MAP
status: stable
confidence: verified
---

# BeginTextCommandSetBlipName

Starts the name of a blip.

```lua
BeginTextCommandSetBlipName(label: string): void
```

## Parameters

- `label` (string): STRING for a free text, or a key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = AddBlipForCoord(120.0, -40.0, 8.0)
BeginTextCommandSetBlipName('STRING')
AddTextComponentSubstringPlayerName('My garage')
EndTextCommandSetBlipName(blip)
```

See also: EndTextCommandSetBlipName
