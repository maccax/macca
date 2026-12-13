---
name: IsCamRendering
kind: native
category: CAM
status: stable
confidence: strong
---

# IsCamRendering

Checks whether the specified script camera is rendering the view.

```lua
IsCamRendering(cam: Cam): boolean
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.

## Returns

true if the specified script camera is rendering the view, otherwise false.

## Notes

Client only.

## Example

```lua
local function cameraIsVisible(cam)
    return DoesCamExist(cam) and IsCamRendering(cam)
end
```

See also: RenderScriptCams, IsCamActive, IsCinematicCamRendering, IsGameplayCamRendering
