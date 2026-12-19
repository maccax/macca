---
name: ClearBlip
kind: native
category: MAP
status: stable
confidence: strong
---

# ClearBlip

Clears what is attached to a map marker. The marker stays.

```lua
ClearBlip(blip: integer): boolean
```

## Parameters

- `blip` (integer): Number of the map marker.

## Returns

true when there was something to clear, otherwise false.

## Notes

Client only. Seen in game on 19/12/2026. The marker still exists afterwards: use RemoveBlip to take it off the map.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(ClearBlip(blip))
```

See also: BlipAddForCoords, DoesBlipExist, SetBlipSprite, SetBlipNameFromTextFile, RemoveBlip
