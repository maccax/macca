---
name: GetWaypointBlipEnumId
kind: function
category: MAP
status: stable
confidence: strong
---

# GetWaypointBlipEnumId

Gives the icon number of the point of the player, for GetFirstBlipInfoId.

```lua
GetWaypointBlipEnumId(): integer
```

## Returns

Always 8.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
local blip = GetFirstBlipInfoId(GetWaypointBlipEnumId())
```

See also: GetFirstBlipInfoId
