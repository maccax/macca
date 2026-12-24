---
name: StopCamPointing
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the camera stops turning towards what it watched
local function lookAway(cam)
    StopCamPointing(cam)
end
```

See also: PointCamAtEntity, AttachCamToEntity, AttachCamToPedBone, PointCamAtCoord
