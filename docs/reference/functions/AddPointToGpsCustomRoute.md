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
-- the line of a race, drawn again from the next checkpoint
local line = { vector3(-2036.0, -5684.0, 3.0), vector3(-1950.0, -5600.0, 3.0), vector3(-1850.0, -5500.0, 3.0) }
local function draw(gate)
    StartGpsCustomRoute('COLOR_RED')
    for i = gate, #line do AddPointToGpsCustomRoute(line[i]) end
    SetGpsCustomRouteRender(true)
end
draw(1)
```

See also: StartGpsCustomRoute, SetGpsCustomRouteRender
