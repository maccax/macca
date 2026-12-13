---
name: PointCamAtEntity
kind: native
category: CAM
status: experimental
confidence: strong
---

# PointCamAtEntity

Aims a scripted camera at an entity with a target offset.

```lua
PointCamAtEntity(camera: Cam, entity: Entity, offset: vector3, relative: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `entity` (Entity): Current world entity handle.
- `offset` (vector3): Displacement along x, y and z in metres, measured from the attachment or target position.
- `relative` (boolean): Selects the reference frame for the offset. The exact effect of the two states on each attachment type requires confirmation.

## Returns

No return value.

## Notes

Client only.

See also: AttachCamToEntity, AttachCamToPedBone, PointCamAtCoord, StopCamPointing
