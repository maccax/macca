---
name: SetCamActive
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCamActive

Activates or deactivates a script camera.

```lua
SetCamActive(cam: Cam, active: boolean): void
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.
- `active` (boolean): true activates the camera, false leaves it inactive.

## Returns

No return value.

## Notes

Client only. A camera made active after yours takes the view, the one of the game's own start included. Called on each frame, SetCamActive takes it back.

## Example

```lua
local cam = CreateCamera("DEFAULT_SCRIPTED_CAMERA", false)
if DoesCamExist(cam) then
    SetCamActive(cam, true)
    print(IsCamActive(cam))
    DestroyCam(cam, false)
end
```

See also: DoesCamExist, DestroyCam
