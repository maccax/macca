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
-- The line of a race, redrawn from here at each checkpoint.
StartGpsCustomRoute('COLOR_RED')
for i = gate, #line do AddPointToGpsCustomRoute(line[i]) end
SetGpsCustomRouteRender(true)
```

See also: AddPointToGpsCustomRoute, SetGpsCustomRouteRender, ClearGpsCustomRoute
