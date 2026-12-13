---
name: StopCamPointing
kind: native
category: CAM
status: experimental
confidence: strong
---

# StopCamPointing

Stops a scripted camera from pointing at its target.

```lua
StopCamPointing(camera: Cam): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

No return value.

## Notes

Client only.

See also: PointCamAtEntity, AttachCamToEntity, AttachCamToPedBone, PointCamAtCoord
