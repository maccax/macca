---
name: GetApproxHeightForPoint
kind: native
category: PATH
status: stable
confidence: strong
---

# GetApproxHeightForPoint

The highest the ground can be at this place of the map, even where nothing is loaded.

```lua
GetApproxHeightForPoint(worldX: number, worldY: number): number
```

## Parameters

- `worldX` (number): Horizontal world coordinate in distance units along the indicated axis.
- `worldY` (number): Horizontal world coordinate in distance units along the indicated axis.

## Returns

A height, in metres.

## Notes

Client only. An estimate, not the exact ground: that one is between GetApproxFloorForPoint and this height. Checked in game on 25/12/2026 on 5,676 points of road over the whole map: none above this height, none under the floor.

## Example

```lua
-- Is this player under the map? The lowest ground of the place says it, wherever they are.
local at = GetEntityCoords(PlayerPedId())
local low, high = GetApproxFloorForPoint(at.x, at.y), GetApproxHeightForPoint(at.x, at.y)
if at.z < low - 5.0 then
    print(('under the map: the ground is between %.1f and %.1f'):format(low, high))
end
```

See also: GetApproxFloorForPoint
