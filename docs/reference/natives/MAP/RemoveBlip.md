---
name: RemoveBlip
kind: native
category: MAP
status: stable
confidence: strong
---

# RemoveBlip

Takes a marker off the map.

```lua
RemoveBlip(blip: integer): void
```

## Parameters

- `blip` (integer): Number of the map marker.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. Give the number itself; do not use it afterwards.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
Wait(10000)
RemoveBlip(blip)
```

See also: BlipAddForCoords, DoesBlipExist, SetBlipSprite, SetBlipNameFromTextFile, ClearBlip
