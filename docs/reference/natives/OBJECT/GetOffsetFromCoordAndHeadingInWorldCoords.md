---
name: GetOffsetFromCoordAndHeadingInWorldCoords
kind: native
category: OBJECT
status: stable
confidence: verified
---

# GetOffsetFromCoordAndHeadingInWorldCoords

Returns the world position obtained by rotating the local offset about the vertical axis and adding the origin.

```lua
GetOffsetFromCoordAndHeadingInWorldCoords(origin: vector3, heading: number, offset: vector3): vector3
```

## Parameters

- `origin` (vector3): World position in metres, ordered x, y, z.
- `heading` (number): Heading around the vertical axis, in degrees. Observed values (0).
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

The world position obtained by rotating the local offset about the vertical axis and adding the origin.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- two metres in front of a place that looks west (90 degrees)
print(GetOffsetFromCoordAndHeadingInWorldCoords(vector3(-2031.6, -5680.0, 3.0), 90.0, vector3(0.0, 2.0, 0.0)))
```

See also: GetOffsetFromEntityInWorldCoords, GetOffsetFromEntityGivenWorldCoords, DoesPickupExist
