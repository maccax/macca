---
name: GetCamCoord
kind: native
category: CAM
status: stable
confidence: verified
---

# GetCamCoord

Returns the script camera’s world position.

```lua
GetCamCoord(cam: Cam): vector3
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.

## Returns

The script camera’s world position.

## Notes

Client only.

## Example

```lua
local function cameraHeight(cam)
    if DoesCamExist(cam) then return GetCamCoord(cam).z end
end
```

See also: GetFinalRenderedCamCoord, SetCamCoord
