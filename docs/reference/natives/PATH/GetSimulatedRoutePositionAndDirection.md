---
name: GetSimulatedRoutePositionAndDirection
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetSimulatedRoutePositionAndDirection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the position and direction at the requested route progress.

```lua
GetSimulatedRoutePositionAndDirection(routeId: integer, fraction: number): (vector3, vector3)
```

## Parameters

- `routeId` (integer): Existing loaded simulated route.
- `fraction` (number): Progress from 0 at the start to 1 at the end.

## Returns

- `positionOut` (vector3): Receives the interpolated position.
- `directionOut` (vector3): Receives the route direction.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- routeId: existing loaded simulated route
print(GetSimulatedRoutePositionAndDirection(routeId, 1.0))
```
