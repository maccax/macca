---
name: LaunchEntityTowardsPoint
kind: native
category: ENTITY
status: stable
confidence: strong
---

# LaunchEntityTowardsPoint

Tries to launch the entity toward the point and returns the calculated speed. Returns -1 for a missing entity. The result does not guarantee movement.

```lua
LaunchEntityTowardsPoint(entity: Entity, landingPoint: vector3, elevationDegrees: number): number
```

## Parameters

- `entity` (Entity): Live entity handle.
- `landingPoint` (vector3): Target point in the world at a nonzero horizontal distance.
- `elevationDegrees` (number): Launch angle above the horizontal in degrees, clamped to -89 through 89.

## Returns

Tries to launch the entity toward the point and returns the calculated speed. Returns -1 for a missing entity. The result does not guarantee movement.

## Notes

Client only. Checked in game on 21/12/2026: a car launched at 45 degrees towards a point 15 m away lands within 20 cm.

## Example

```lua
print(LaunchEntityTowardsPoint(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0))
```
