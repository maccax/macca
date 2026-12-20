---
name: SetBlipName
kind: function
category: MAP
status: stable
confidence: verified
---

# SetBlipName

Gives a map marker a name of your own.

```lua
SetBlipName(blip: integer, name: string): boolean
```

## Parameters

- `blip` (integer): Number of the map marker.
- `name` (string): The name shown on the map.

## Returns

false when the marker does not exist.

## Notes

Client only. SetBlipNameFromTextFile takes a text of the game instead. Seen in game on 20/12/2026.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
SetBlipName(blip, 'My garage')
```

See also: SetBlipNameFromTextFile, BlipAddForCoords
