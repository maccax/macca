---
name: StartGpsCustomRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# StartGpsCustomRoute

Starts a new GPS line that follows your own points exactly, with no point yet. Nothing shows until SetGpsCustomRouteRender.

```lua
StartGpsCustomRoute(color: Hash?): void
```

## Parameters

- `color` (Hash): A colour of the game's display, by its name or its hash: COLOR_RED, COLOR_OBJECTIVE (by default)...

## Returns

Nothing.

## Notes

Client only. One route at a time for each player: the last one shown, whichever kind it is and whichever resource asked for it.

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

See also: AddPointToGpsCustomRoute, SetGpsCustomRouteRender, ClearGpsCustomRoute
