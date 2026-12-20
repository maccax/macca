---
name: SetBlipRouteColour
kind: function
category: HUD
status: stable
confidence: verified
---

# SetBlipRouteColour

The colour of the route to this blip, COLOR_OBJECTIVE by default.

```lua
SetBlipRouteColour(blip: Blip, color: Hash): void
```

## Parameters

- `blip` (Blip): The blip.
- `color` (Hash): A colour of the game's display, by its name or its hash: COLOR_RED...

## Returns

Nothing.

## Notes

Client only. Before or after SetBlipRoute.

## Example

```lua
local blip = BlipAddForCoords('blip_style_activity', garage)
SetBlipRouteColour(blip, 'COLOR_RED')
SetBlipRoute(blip, true)
```

See also: SetBlipRoute
