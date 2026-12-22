---
name: GetWorldPointFromEulerTransform
kind: native
category: OBJECT
status: stable
confidence: verified
---

# GetWorldPointFromEulerTransform

Rotates a local point by the three Euler angles in degrees and adds the origin to return its world position.

```lua
GetWorldPointFromEulerTransform(origin: vector3, euler: vector3, localPoint: vector3): vector3
```

## Parameters

- `origin` (vector3): World origin of the local coordinate system.
- `euler` (vector3): Rotation about the three axes, in degrees.
- `localPoint` (vector3): Coordinates relative to the supplied origin before rotation.

## Returns

Three-component vector.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetWorldPointFromEulerTransform(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId())))
```
