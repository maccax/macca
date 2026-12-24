---
name: SetBlipRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# SetBlipRoute

Shows on the minimap and the map the route to a blip.

```lua
SetBlipRoute(blip: Blip, shown: boolean): void
```

## Parameters

- `blip` (Blip): The blip to go to.
- `shown` (boolean): true: the route to it shows; false: it leaves the map.

## Returns

Nothing.

## Notes

Client only. One route at a time for each player, this one or the one of SetGpsMultiRouteRender: the last one shown. It leaves the map when the resource stops.

## Example

```lua
local garage = vector3(-2036.0, -5684.0, 3.0)
local blip = BlipAddForCoords('blip_style_activity', garage)
SetBlipRouteColour(blip, 'COLOR_RED')
SetBlipRoute(blip, true)
```

See also: SetBlipRouteColour, StartGpsMultiRoute
