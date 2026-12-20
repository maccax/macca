---
name: EndTextCommandSetBlipName
kind: function
category: MAP
status: stable
confidence: verified
---

# EndTextCommandSetBlipName

Gives the text to a blip as its name.

```lua
EndTextCommandSetBlipName(blip: integer): void
```

## Parameters

- `blip` (integer): The blip.

## Returns

No return value.

## Notes

Client only. The name shows on the map of the pause menu. 500 bytes at most. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = AddBlipForCoord(120.0, -40.0, 8.0)
BeginTextCommandSetBlipName('STRING')
AddTextComponentSubstringPlayerName('My garage')
EndTextCommandSetBlipName(blip)
```

See also: BeginTextCommandSetBlipName, AddBlipForCoord
