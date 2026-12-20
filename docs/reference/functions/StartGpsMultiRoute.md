---
name: StartGpsMultiRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# StartGpsMultiRoute

Starts a new GPS route made of your own points, with no point yet. Nothing shows until SetGpsMultiRouteRender.

```lua
StartGpsMultiRoute(color: Hash?): void
```

## Parameters

- `color` (Hash): A colour of the game's display, by its name or its hash: COLOR_RED, COLOR_OBJECTIVE (by default)...

## Returns

Nothing.

## Notes

Client only. One route at a time for each player: the last one shown, whichever resource asked for it. The route set by the player on the map is separate.

## Example

```lua
StartGpsMultiRoute('COLOR_OBJECTIVE')
AddPointToGpsMultiRoute(garage)
AddPointToGpsMultiRoute(port)
SetGpsMultiRouteRender(true)
```

See also: AddPointToGpsMultiRoute, SetGpsMultiRouteRender, ClearGpsMultiRoute
