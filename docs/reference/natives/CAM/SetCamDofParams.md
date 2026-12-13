---
name: SetCamDofParams
kind: native
category: CAM
status: experimental
confidence: guess
---

# SetCamDofParams

Applies a depth-of-field settings record to a scripted camera.

```lua
SetCamDofParams(camera: Cam, dofSettings: DofSettings*): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `dofSettings` (DofSettings*): Input record containing camera focus values and individual flags. A native address to a live record is required.

## Returns

No return value.

## Notes

The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: SetCamFocusDistance, SetCamNearClip, SetCamFarClip
