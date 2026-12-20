---
name: AddPointToGpsCustomRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# AddPointToGpsCustomRoute

Adds the next point of the line.

```lua
AddPointToGpsCustomRoute(x: number, y: number, z: number): void
```

## Parameters

- `x` (number): X of the place, or a vector3 for the three.
- `y` (number): Y of the place.
- `z` (number): Z of the place.

## Returns

Nothing.

## Notes

Client only. Up to 1,024 points; one every 15 to 40 metres follows a road well.

## Example

```lua
-- The line of a race, redrawn from here at each checkpoint.
StartGpsCustomRoute('COLOR_RED')
for i = next, #line do AddPointToGpsCustomRoute(line[i]) end
SetGpsCustomRouteRender(true)
```

See also: StartGpsCustomRoute, SetGpsCustomRouteRender
