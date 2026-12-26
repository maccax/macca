---
name: DestroyCam
kind: native
category: CAM
status: stable
confidence: verified
---

# DestroyCam

Destroys a script camera.

```lua
DestroyCam(cam: Cam, scriptHostCam: boolean = false): void
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.
- `scriptHostCam` (boolean): Destruction mode for the script host. false is used for a camera created by the caller. The true case is not confirmed yet. Default is false.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function closeCamera(cam)
    RenderScriptCams(false, false)
    if DoesCamExist(cam) then DestroyCam(cam, false) end
end
```

See also: SetCamActive, CreateCamera
