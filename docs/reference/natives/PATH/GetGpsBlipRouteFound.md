---
name: GetGpsBlipRouteFound
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGpsBlipRouteFound())
```

See also: IsWaypointActive, GetWaypointCoords, GetGpsBlipRouteLength, SetWaypointOff
