---
name: IsCamActive
kind: native
category: CAM
status: stable
confidence: strong
---

# IsCamActive

Checks whether the specified script camera is active.

```lua
IsCamActive(cam: Cam): boolean
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.

## Returns

true if the specified script camera is active, otherwise false.

## Notes

Client only.

## Example

```lua
local function cameraIsActive(cam)
    return DoesCamExist(cam) and IsCamActive(cam)
end
```

See also: IsCamRendering, DoesCamExist
