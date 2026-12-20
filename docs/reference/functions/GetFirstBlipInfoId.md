---
name: GetFirstBlipInfoId
kind: function
category: MAP
status: stable
confidence: verified
---

# GetFirstBlipInfoId

Gives the point the player put on the map.

```lua
GetFirstBlipInfoId(sprite: integer): integer
```

## Parameters

- `sprite` (integer): 8: the point of the player on the map.

## Returns

The blip, or 0 when there is none.

## Notes

Client only. Any other number gives 0: the icons of the game are names. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = GetFirstBlipInfoId(8)
if DoesBlipExist(blip) then print(GetBlipInfoIdCoord(blip)) end
```

See also: GetBlipInfoIdCoord, SetNewWaypoint
