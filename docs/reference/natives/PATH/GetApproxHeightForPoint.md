---
name: GetApproxHeightForPoint
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetApproxHeightForPoint(1.0, 1.0))
```
