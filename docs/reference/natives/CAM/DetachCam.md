---
name: DetachCam
kind: native
category: CAM
status: stable
confidence: strong
---

# DetachCam

Detaches a scripted camera from its attachment target.

```lua
DetachCam(camera: Cam): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the camera no longer follows anyone
local function stopFollowing(cam)
    DetachCam(cam)
end
```

See also: CreateCameraWithParams, SetCamActiveWithInterp, SetCamParams, DestroyCam
