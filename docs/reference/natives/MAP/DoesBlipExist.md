---
name: DoesBlipExist
kind: native
category: MAP
status: stable
confidence: strong
---

# DoesBlipExist

Tells whether a map marker exists.

```lua
DoesBlipExist(blip: integer): boolean
```

## Parameters

- `blip` (integer): Number of the map marker.

## Returns

true while the marker exists, false once it is removed.

## Notes

Client only. Seen in game on 19/12/2026.

## Example

```lua
local blip = BlipAddForCoords('blip_style_race_checkpoint', GetEntityCoords(PlayerPedId()))
print(DoesBlipExist(blip)) -- true
RemoveBlip(blip)
print(DoesBlipExist(blip)) -- false
```

See also: BlipAddForCoords, SetBlipSprite, SetBlipNameFromTextFile, ClearBlip, RemoveBlip
