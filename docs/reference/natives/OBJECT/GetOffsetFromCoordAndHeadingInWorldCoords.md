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
- `heading` (number): Heading around the vertical axis, in radians. Observed values (0).
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

The world position obtained by rotating the local offset about the vertical axis and adding the origin.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetOffsetFromCoordAndHeadingInWorldCoords(GetEntityCoords(PlayerPedId()), 1.0, GetEntityCoords(PlayerPedId())))
```

See also: GetOffsetFromEntityInWorldCoords, GetOffsetFromEntityGivenWorldCoords, DoesPickupExist
