---
name: IsWaypointActive
kind: native
category: MAP
status: stable
confidence: verified
---

# IsWaypointActive

Reports whether a user waypoint is active on the map.

```lua
IsWaypointActive(): boolean
```

## Returns

True if a user waypoint is active on the map, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWaypointActive())
```

See also: GetWaypointCoords, GetGpsBlipRouteFound, GetGpsBlipRouteLength, SetWaypointOff
