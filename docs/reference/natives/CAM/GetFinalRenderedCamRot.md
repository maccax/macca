---
name: GetFinalRenderedCamRot
kind: native
category: CAM
status: experimental
confidence: verified
---

# GetFinalRenderedCamRot

Reads Euler angles for the final rendered camera.

```lua
GetFinalRenderedCamRot(rotationOrder: integer): vector3
```

## Parameters

- `rotationOrder` (integer): Euler axis-order selector. Mode 2 is used for script cameras. Observed value 2.

## Returns

Euler angles of the rendered view in degrees, in the requested order.

## Notes

Client only.

See also: GetFinalRenderedCamCoord, IsCinematicCamRendering, IsFirstPersonAimCamActive, IsAimCamActive
