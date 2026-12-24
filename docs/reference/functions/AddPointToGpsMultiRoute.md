---
name: AddPointToGpsMultiRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# AddPointToGpsMultiRoute

Adds the next place the route goes through.

```lua
AddPointToGpsMultiRoute(x: number, y: number, z: number): void
```

## Parameters

- `x` (number): X of the place, or a vector3 for the three.
- `y` (number): Y of the place.
- `z` (number): Z of the place.

## Returns

Nothing.

## Notes

Client only. Up to 1,024 points. They are used at the next SetGpsMultiRouteRender(true).

## Example

```lua
-- two stops on the same road
local garage, port = vector3(-2036.0, -5684.0, 3.0), vector3(-1850.0, -5500.0, 3.0)
StartGpsMultiRoute('COLOR_OBJECTIVE')
AddPointToGpsMultiRoute(garage)
AddPointToGpsMultiRoute(port)
SetGpsMultiRouteRender(true)
```

See also: StartGpsMultiRoute, SetGpsMultiRouteRender
