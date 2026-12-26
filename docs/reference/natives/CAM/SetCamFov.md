---
name: SetCamFov
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCamFov

Sets the field of view of a scripted camera in degrees.

```lua
SetCamFov(camera: Cam, fov: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `fov` (number): Field of view in degrees, clamped to 1-130 inclusive. Seen in the game: 30, 32.5, 68.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: framings read with their field of view are shown as read.

## Example

```lua
local camera = CreateCamera(`DEFAULT_SCRIPTED_CAMERA`, true)
SetCamFov(camera, 50.0)
```

See also: CreateCameraWithParams, SetCamParams, GetCamFov
