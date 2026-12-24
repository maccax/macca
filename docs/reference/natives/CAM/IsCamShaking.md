---
name: IsCamShaking
kind: native
category: CAM
status: stable
confidence: strong
---

# IsCamShaking

Checks whether a scripted camera has an active shake.

```lua
IsCamShaking(camera: Cam): boolean
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

True if a scripted camera has an active shake.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- stop at once
local function steady(cam)
    if IsCamShaking(cam) then StopCamShaking(cam, true) end
end
```

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsGameplayCamShaking
