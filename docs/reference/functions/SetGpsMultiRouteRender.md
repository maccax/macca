---
name: SetGpsMultiRouteRender
kind: function
category: HUD
status: stable
confidence: verified
---

# SetGpsMultiRouteRender

Shows on the minimap and the map the route through your points, in order and by the roads, with the distance left; or hides it.

```lua
SetGpsMultiRouteRender(shown: boolean): void
```

## Parameters

- `shown` (boolean): true: the route is worked out and drawn; false: it leaves the map and keeps its points.

## Returns

Nothing. An error without any point.

## Notes

Client only. The game finds the way one leg after the other, as a driver who obeys one-way streets would go: for a race with its own line, use SetGpsCustomRouteRender. The player must be in a vehicle or near a road. The route leaves the map when the resource stops.

## Example

```lua
-- two stops on the same road
local garage, port = vector3(-2036.0, -5684.0, 3.0), vector3(-1850.0, -5500.0, 3.0)
StartGpsMultiRoute('COLOR_OBJECTIVE')
AddPointToGpsMultiRoute(garage)
AddPointToGpsMultiRoute(port)
SetGpsMultiRouteRender(true)
```

See also: StartGpsMultiRoute, ClearGpsMultiRoute, SetGpsCustomRouteRender
