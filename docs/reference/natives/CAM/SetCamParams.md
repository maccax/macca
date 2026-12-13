---
name: SetCamParams
kind: native
category: CAM
status: experimental
confidence: probable
---

# SetCamParams

Applies position, rotation and field of view to a scripted camera with optional interpolation.

```lua
SetCamParams(camera: Cam, position: vector3, rotation: vector3, fov: number, durationMs: integer, positionCurve: integer, rotationCurve: integer, rotationOrder: integer, optionA: boolean, optionB: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `position` (vector3): World position in metres, in x, y, z order.
- `rotation` (vector3): Euler rotation in degrees about x, y and z.
- `fov` (number): Camera field of view in degrees.
- `durationMs` (integer): Duration in milliseconds. Observed value 0.
- `positionCurve` (integer): Interpolation curve selector applied to the position channel. Accepted selectors are 0 to 41. Observed values 21, 30.
- `rotationCurve` (integer): Interpolation curve selector for orientation and related channels. Accepted selectors are 0 to 41. Observed value 21.
- `rotationOrder` (integer): Euler axis-order selector. Mode 2 is used for script cameras. Observed value 2.
- `optionA` (boolean): Marks position and orientation for an immediate update when the transition duration is zero. All observed calls set it to true.
- `optionB` (boolean): Option passed when setting up the interpolating camera. All observed calls use false. The visual difference is unconfirmed.

## Returns

No return value.

See also: SetCamFov, CreateCameraWithParams, GetCamFov, SetCamActiveWithInterp
