---
name: GetDistanceBetweenCoords
kind: function
category: MATH
status: stable
confidence: verified
---

# GetDistanceBetweenCoords

Gives the distance between two points.

```lua
GetDistanceBetweenCoords(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, withHeight?: boolean): number
```

## Parameters

- `x1` (number): First point.
- `y1` (number): First point.
- `z1` (number): First point.
- `x2` (number): Second point.
- `y2` (number): Second point.
- `z2` (number): Second point.
- `withHeight` (boolean): true: in 3D; otherwise flat.

## Returns

Metres.

## Notes

Client only. #(a - b) with two vector3 does the same and costs less. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetDistanceBetweenCoords(0.0, 0.0, 0.0, 3.0, 4.0, 0.0, true)) -- 5.0
```

See also: GetEntityCoords
