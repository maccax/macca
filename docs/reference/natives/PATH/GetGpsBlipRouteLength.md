---
name: GetGpsBlipRouteLength
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGpsBlipRouteLength())
```

See also: IsWaypointActive, GetWaypointCoords, GetGpsBlipRouteFound, SetWaypointOff
