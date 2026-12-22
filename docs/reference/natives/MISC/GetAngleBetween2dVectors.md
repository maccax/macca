---
name: GetAngleBetween2dVectors
kind: native
category: MISC
status: stable
confidence: strong
---

# GetAngleBetween2dVectors

Returns the angle between two planar vectors.

```lua
GetAngleBetween2dVectors(x1: number, y1: number, x2: number, y2: number): number
```

## Parameters

- `x1` (number): X component of the first vector.
- `y1` (number): Y component of the first vector.
- `x2` (number): X component of the second vector.
- `y2` (number): Y component of the second vector.

## Returns

The angle between two planar vectors.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetAngleBetween2dVectors(1.0, 0.0, 0.0, 1.0))
```

See also: GetHeadingFromVector2d, GetEntityHeading
