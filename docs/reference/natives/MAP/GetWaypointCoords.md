---
name: GetWaypointCoords
kind: native
category: MAP
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWaypointCoords())
```

See also: IsWaypointActive, GetGpsBlipRouteFound, GetGpsBlipRouteLength, SetWaypointOff
