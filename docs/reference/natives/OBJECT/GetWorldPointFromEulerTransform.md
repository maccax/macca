---
name: GetWorldPointFromEulerTransform
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# GetWorldPointFromEulerTransform

Rotates a local point by the three Euler angles in radians and adds the origin to return its world position.

```lua
GetWorldPointFromEulerTransform(origin: vector3, eulerRadians: vector3, localPoint: vector3): vector3
```

## Parameters

- `origin` (vector3): World origin of the local coordinate system.
- `eulerRadians` (vector3): Rotation about the three axes, in radians.
- `localPoint` (vector3): Coordinates relative to the supplied origin before rotation.

## Returns

Three-component vector.

## Notes

Experimental client call.
