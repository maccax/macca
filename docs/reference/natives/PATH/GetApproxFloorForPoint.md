---
name: GetApproxFloorForPoint
kind: native
category: PATH
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetApproxFloorForPoint(1.0, 1.0))
```
