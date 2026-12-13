---
name: PointCamAtCoord
kind: native
category: CAM
status: experimental
confidence: strong
---

# PointCamAtCoord

Points a scripted camera at a fixed world position.

```lua
PointCamAtCoord(camera: Cam, position: vector3): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `position` (vector3): World position in metres, in x, y, z order.

## Returns

No return value.

## Notes

Client only.

See also: PointCamAtEntity, AttachCamToEntity, AttachCamToPedBone, StopCamPointing
