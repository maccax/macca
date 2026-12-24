---
name: StopCamShaking
kind: native
category: CAM
status: stable
confidence: strong
---

# StopCamShaking

Stops shaking a scripted camera.

```lua
StopCamShaking(camera: Cam, immediate: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `immediate` (boolean): Requests an immediate stop when true and a wind-down when false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the shake dies down
local function calmDown(cam)
    StopCamShaking(cam, false)
end
```

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking
