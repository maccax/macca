---
name: CreateCamera
kind: native
category: CAM
status: stable
confidence: verified
---

# CreateCamera

Creates a script camera of the requested type.

```lua
CreateCamera(cameraType: Hash, active: boolean = false): Cam
```

## Parameters

- `cameraType` (Hash): Script camera type name or hash, e.g. "DEFAULT_SCRIPTED_CAMERA".
- `active` (boolean): true activates the camera, false leaves it inactive. Default is false.

## Returns

The integer handle of the new script camera.

## Notes

Client only.

## Example

```lua
local cam = CreateCamera("DEFAULT_SCRIPTED_CAMERA", false)
if DoesCamExist(cam) then DestroyCam(cam, false) end
```

See also: SetCamActive, RenderScriptCams, DestroyCam
