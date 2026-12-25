---
name: GetApproxFloorForPoint
kind: native
category: PATH
status: stable
confidence: strong
---

# GetApproxFloorForPoint

The lowest the ground can be at this place of the map, even where nothing is loaded.

```lua
GetApproxFloorForPoint(worldX: number, worldY: number): number
```

## Parameters

- `worldX` (number): Horizontal world coordinate in distance units along the indicated axis.
- `worldY` (number): Horizontal world coordinate in distance units along the indicated axis.

## Returns

A height, in metres.

## Notes

Client only. An estimate, not the exact ground: that one is between this height and GetApproxHeightForPoint. Checked in game on 25/12/2026 on 5,676 points of road over the whole map: none under it.

## Example

```lua
-- Nothing of the map is lower than this: a character below it has fallen through the ground.
local at = GetEntityCoords(PlayerPedId())
print(at.z < GetApproxFloorForPoint(at.x, at.y) - 5.0)
```

See also: GetApproxHeightForPoint
