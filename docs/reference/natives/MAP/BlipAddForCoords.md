---
name: BlipAddForCoords
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForCoords

Places a marker on the map, with a style of the game.

```lua
BlipAddForCoords(styleHash: Hash, position: vector3): integer
```

## Parameters

- `styleHash` (Hash): Name of the style, or its key. Seen: blip_style_race_checkpoint, blip_style_race_finish, blip_style_activity_priority.
- `position` (vector3): Where the marker is placed.

## Returns

Number of the marker.

## Notes

Client only. Seen in game on 19/12/2026.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
Wait(10000)
RemoveBlip(blip)
```

See also: DoesBlipExist, SetBlipSprite, SetBlipNameFromTextFile, ClearBlip, RemoveBlip
