---
name: PointCamAtCoord
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function lookAt(cam, place)
    PointCamAtCoord(cam, place)
end
```

See also: PointCamAtEntity, AttachCamToEntity, AttachCamToPedBone, StopCamPointing
