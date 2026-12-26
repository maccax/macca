---
name: SetCamNearClip
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamNearClip

Sets the near clipping distance of a scripted camera.

```lua
SetCamNearClip(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Near clipping distance in metres, with a minimum of 0.01. Seen in the game: 0.05.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- things very close to the camera still show
local function closeUp(cam)
    SetCamNearClip(cam, 0.05)
end
```

See also: SetCamFocusDistance, SetCamDofParams, SetCamFarClip
