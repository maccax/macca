---
name: GetGpsBlipRouteLength
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetGpsBlipRouteLength

Returns the length of the current GPS route as a whole number of world distance units.

```lua
GetGpsBlipRouteLength(): integer
```

## Returns

Route distance truncated to a whole world-distance unit.

## Notes

Client only.

See also: IsWaypointActive, GetWaypointCoords, GetGpsBlipRouteFound, SetWaypointOff
