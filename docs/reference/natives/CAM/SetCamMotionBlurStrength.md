---
name: SetCamMotionBlurStrength
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamMotionBlurStrength

Sets motion blur strength for a scripted camera.

```lua
SetCamMotionBlurStrength(camera: Cam, blurStrength: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `blurStrength` (number): Motion blur strength, clamped to the interval 0-100. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- no blur when the camera moves
local function sharp(cam)
    SetCamMotionBlurStrength(cam, 0.0)
end
```

See also: AllowMotionBlurDecay
