---
name: GetWaypointCoords
kind: native
category: MAP
status: experimental
confidence: strong
---

# GetWaypointCoords

Reads the world position of the current map waypoint. Check that a waypoint is active first.

```lua
GetWaypointCoords(): vector3
```

## Returns

A three-component position in world coordinates.

## Notes

Client only.

See also: IsWaypointActive, GetGpsBlipRouteFound, GetGpsBlipRouteLength, SetWaypointOff
