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
StartGpsMultiRoute('COLOR_OBJECTIVE')
AddPointToGpsMultiRoute(garage)
AddPointToGpsMultiRoute(port)
SetGpsMultiRouteRender(true)
```

See also: StartGpsMultiRoute, ClearGpsMultiRoute, SetGpsCustomRouteRender
