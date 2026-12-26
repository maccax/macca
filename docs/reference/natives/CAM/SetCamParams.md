---
name: SetCamParams
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCamParams

Applies position, rotation and field of view to a scripted camera with optional interpolation.

```lua
SetCamParams(camera: Cam, position: vector3, rotation: vector3, fov: number, durationMs: integer, positionCurve: integer, rotationCurve: integer, rotationOrder: integer, updateWhenInstant: boolean = true, interpolationOption: boolean = false): void
```

## Parameters

- `camera` (Cam): Camera handle returned at creation.
- `position` (vector3): World position in metres, in x, y, z order.
- `rotation` (vector3): Euler rotation in degrees about x, y and z.
- `fov` (number): Camera field of view in degrees.
- `durationMs` (integer): Duration in milliseconds. Seen in the game: 0.
- `positionCurve` (integer): Interpolation curve selector applied to the position channel. Accepted selectors are 0-41. Seen in the game: 21, 30.
- `rotationCurve` (integer): Interpolation curve selector for orientation and related channels. Accepted selectors are 0-41. Seen in the game: 21.
- `rotationOrder` (integer): Euler axis order. A value of 2 has been observed.
- `updateWhenInstant` (boolean): Marks position and orientation for an immediate update when the transition duration is zero. All observed calls set it to true.
- `interpolationOption` (boolean): Option passed when setting up the interpolating camera. All observed calls use false. The visual difference is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- the camera goes up five metres in two seconds
local function rise(cam)
    SetCamParams(cam, GetCamCoord(cam) + vector3(0.0, 0.0, 5.0), GetCamRot(cam, 2), 50.0, 2000, 0, 0, 2)
end
```

See also: SetCamFov, CreateCameraWithParams, GetCamFov, SetCamActiveWithInterp
