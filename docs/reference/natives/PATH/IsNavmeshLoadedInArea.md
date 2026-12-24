---
name: IsNavmeshLoadedInArea
kind: native
category: PATH
status: stable
confidence: strong
---

# IsNavmeshLoadedInArea

Checks navigation mesh coverage between two world-space bounds.

```lua
IsNavmeshLoadedInArea(lowerCorner: vector3, upperCorner: vector3): boolean
```

## Parameters

- `lowerCorner` (vector3): Corner defining one extreme of the world-space query box.
- `upperCorner` (vector3): Corner defining one extreme of the world-space query box.

## Returns

Checks navigation mesh coverage between two world-space bounds.

## Notes

Client only. Seen in game on 22/12/2026. It answers true for the ordinary ground of the place, even under a city put there by a layer: that one needs NavmeshActivateSwap.

## Example

```lua
-- can characters find their way around the player yet?
local at, reach = GetEntityCoords(PlayerPedId()), vector3(20.0, 20.0, 5.0)
print(IsNavmeshLoadedInArea(at - reach, at + reach))
```
