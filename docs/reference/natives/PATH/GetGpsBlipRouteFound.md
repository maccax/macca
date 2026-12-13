---
name: GetGpsBlipRouteFound
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetGpsBlipRouteFound

Reports whether GPS found a route for the map destination.

```lua
GetGpsBlipRouteFound(): boolean
```

## Returns

True if GPS found a route for the map destination, otherwise false.

## Notes

Client only.

See also: IsWaypointActive, GetWaypointCoords, GetGpsBlipRouteLength, SetWaypointOff
