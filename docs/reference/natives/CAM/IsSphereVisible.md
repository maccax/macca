---
name: IsSphereVisible
kind: native
category: CAM
status: stable
confidence: strong
---

# IsSphereVisible

Tests a world-space sphere against the camera view.

```lua
IsSphereVisible(position: vector3, radius: number): boolean
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `radius` (number): Sphere or interaction radius in world metres. Use a nonnegative distance. Seen in the game: 0.5, 5, 10, 20.

## Returns

True if the sphere is visible to the camera.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSphereVisible(GetEntityCoords(PlayerPedId()), 1.0))
```

See also: GetHudScreenPositionFromWorldPosition, GetScreenCoordFromWorldCoord
