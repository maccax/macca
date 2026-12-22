---
name: GetHeadingFromVector2d
kind: native
category: MISC
status: stable
confidence: strong
---

# GetHeadingFromVector2d

Returns the heading in degrees corresponding to the supplied planar direction.

```lua
GetHeadingFromVector2d(x: number, y: number): number
```

## Parameters

- `x` (number): X component of the direction vector.
- `y` (number): Y component of the direction vector.

## Returns

The heading in degrees corresponding to the supplied planar direction.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
print(GetHeadingFromVector2d(0.0, 1.0))
```

See also: GetEntityHeading, GetAngleBetween2dVectors
