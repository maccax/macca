---
name: DoesCamExist
kind: native
category: CAM
status: stable
confidence: verified
---

# DoesCamExist

Checks whether the script camera handle identifies an existing camera.

```lua
DoesCamExist(cam: Cam): boolean
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.

## Returns

true if the script camera handle identifies an existing camera, otherwise false.

## Notes

Client only.

## Example

```lua
local cam = CreateCamera("DEFAULT_SCRIPTED_CAMERA", false)
if DoesCamExist(cam) then DestroyCam(cam, false) end
```

See also: IsCamActive, SetCamActive
