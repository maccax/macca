---
name: AllowMotionBlurDecay
kind: native
category: CAM
status: stable
confidence: strong
---

# AllowMotionBlurDecay

Controls whether motion blur on this camera can decay.

```lua
AllowMotionBlurDecay(camera: Cam, enabled: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the blur fades after a fast movement
local function soften(cam)
    AllowMotionBlurDecay(cam, true)
end
```

See also: SetCamMotionBlurStrength
