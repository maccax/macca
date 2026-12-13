---
name: AttachCamToPedBone
kind: native
category: CAM
status: experimental
confidence: strong
---

# AttachCamToPedBone

Attaches a scripted camera to a ped bone at a spatial offset.

```lua
AttachCamToPedBone(camera: Cam, ped: Ped, boneId: integer, offset: vector3, relative: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `ped` (Ped): Live ped handle.
- `boneId` (integer): Ped bone identifier. The value 21030 is used for a camera attachment.
- `offset` (vector3): Displacement along x, y and z in metres, measured from the attachment or target position.
- `relative` (boolean): Selects the reference frame for the offset. The exact effect of the two states on each attachment type requires confirmation.

## Returns

No return value.

## Notes

Client only.

See also: PointCamAtEntity, AttachCamToEntity, PointCamAtCoord, StopCamPointing
