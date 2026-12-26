---
name: GetCamRot
kind: native
category: CAM
status: stable
confidence: verified
---

# GetCamRot

Returns the script camera's Euler angles in degrees.

```lua
GetCamRot(cam: Cam, rotationOrder: integer = 2): vector3
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.
- `rotationOrder` (integer): Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.

## Returns

The script camera's Euler angles in degrees.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local function cameraHeading(cam)
    if DoesCamExist(cam) then return GetCamRot(cam, 2).z end
end
```

See also: GetGameplayCamRot, SetCamRot
