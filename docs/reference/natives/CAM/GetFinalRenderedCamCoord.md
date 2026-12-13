---
name: GetFinalRenderedCamCoord
kind: native
category: CAM
status: experimental
confidence: verified
---

# GetFinalRenderedCamCoord

Reads the world position of the camera that supplies the final rendered view.

```lua
GetFinalRenderedCamCoord(): vector3
```

## Returns

Final camera world position in metres.

## Notes

Client only.

See also: GetFinalRenderedCamRot, IsCinematicCamRendering, IsFirstPersonAimCamActive, IsAimCamActive
