---
name: SetCamFocusDistance
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamFocusDistance

Sets the camera's depth-of-field focus distance.

```lua
SetCamFocusDistance(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Distance in world metres. Seen in the game: 0.5, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- what is three metres away is sharp
local function portrait(cam)
    SetCamFocusDistance(cam, 3.0)
end
```

See also: SetCamDofParams, SetCamNearClip, SetCamFarClip
