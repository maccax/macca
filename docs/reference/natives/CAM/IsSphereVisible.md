---
name: IsSphereVisible
kind: native
category: CAM
status: experimental
confidence: strong
---

# IsSphereVisible

Tests a world-space sphere against the camera view.

```lua
IsSphereVisible(position: vector3, radius: number): boolean
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Observed values 0.5, 5, 10, 20.

## Returns

True if the sphere is visible to the camera.

## Notes

Client only.

See also: GetHudScreenPositionFromWorldPosition, GetScreenCoordFromWorldCoord
