---
name: GetApproxHeightForPoint
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetApproxHeightForPoint

Estimates terrain height at a horizontal map position.

```lua
GetApproxHeightForPoint(worldX: number, worldY: number): number
```

## Parameters

- `worldX` (number): Horizontal world coordinate in distance units along the indicated axis.
- `worldY` (number): Horizontal world coordinate in distance units along the indicated axis.

## Returns

Estimated vertical coordinate in world units.

## Notes

Client only.
