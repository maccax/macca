---
name: GetApproxFloorForPoint
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetApproxFloorForPoint

Returns the approximate floor elevation at the two horizontal coordinates.

```lua
GetApproxFloorForPoint(worldX: number, worldY: number): number
```

## Parameters

- `worldX` (number): Horizontal world coordinate in distance units along the indicated axis.
- `worldY` (number): Horizontal world coordinate in distance units along the indicated axis.

## Returns

Estimated vertical coordinate in world units.

## Notes

Client only.
