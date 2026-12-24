---
name: SetGpsCustomRouteRender
kind: function
category: HUD
status: stable
confidence: verified
---

# SetGpsCustomRouteRender

Shows on the minimap and the map a line that goes straight from one of your points to the next, or hides it.

```lua
SetGpsCustomRouteRender(shown: boolean): void
```

## Parameters

- `shown` (boolean): true: the line shows; false: it leaves the map and keeps its points.

## Returns

Nothing.

## Notes

Client only. The game does not look for roads. The line starts at the point nearest to the player, and the ones before it are left out: if it comes back near them, as on a circuit, give only the part ahead, or its start is lost. To change it, start a new one and show it: no need to clear it first. An error without any point. It leaves the map when the resource stops.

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

See also: StartGpsCustomRoute, ClearGpsCustomRoute, SetGpsMultiRouteRender
