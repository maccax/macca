---
name: SetCamFarClip
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamFarClip

Sets the far clipping distance of a scripted camera.

```lua
SetCamFarClip(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Distance in world metres.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCamFarClip(cam, 1.0)
```

See also: SetCamFocusDistance, SetCamDofParams, SetCamNearClip
