---
name: GetSimulatedRoutePositionAndDirection
kind: native
category: PATH
status: stable
confidence: strong
---

# GetSimulatedRoutePositionAndDirection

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local positionOut, directionOut = GetSimulatedRoutePositionAndDirection(0, 1.0)
print(positionOut, directionOut)
```
