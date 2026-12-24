---
name: AttachCamToEntity
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- five seconds seen from behind the player
CreateThread(function()
    local cam = CreateCamera('DEFAULT_SCRIPTED_CAMERA', true)
    AttachCamToEntity(cam, PlayerPedId(), vector3(0.0, -3.0, 1.0), true)
    RenderScriptCams(true)
    Wait(5000)
    RenderScriptCams(false)
    DestroyCam(cam, false)
end)
```

See also: PointCamAtEntity, AttachCamToPedBone, PointCamAtCoord, StopCamPointing
