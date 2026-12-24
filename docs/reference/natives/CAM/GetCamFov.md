---
name: GetCamFov
kind: native
category: CAM
status: stable
confidence: verified
---

# GetCamFov

Reads the field of view of a scripted camera in degrees.

```lua
GetCamFov(camera: Cam): number
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

Camera field of view in degrees.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- half the field of view: everything looks closer
local function zoom(cam)
    SetCamFov(cam, GetCamFov(cam) / 2)
end
```

See also: SetCamFov, CreateCameraWithParams, SetCamParams
