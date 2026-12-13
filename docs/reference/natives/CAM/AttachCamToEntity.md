---
name: AttachCamToEntity
kind: native
category: CAM
status: experimental
confidence: strong
---

# AttachCamToEntity

Attaches a scripted camera to an entity with a spatial offset.

```lua
AttachCamToEntity(camera: Cam, entity: Entity, offset: vector3, relative: boolean): void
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

See also: PointCamAtEntity, AttachCamToPedBone, PointCamAtCoord, StopCamPointing
