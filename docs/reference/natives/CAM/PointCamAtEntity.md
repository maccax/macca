---
name: PointCamAtEntity
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the camera keeps looking at the player
local function watchMe(cam)
    PointCamAtEntity(cam, PlayerPedId(), vector3(0.0, 0.0, 0.0), true)
end
```

See also: AttachCamToEntity, AttachCamToPedBone, PointCamAtCoord, StopCamPointing
