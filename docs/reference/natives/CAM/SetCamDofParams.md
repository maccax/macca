---
name: SetCamDofParams
kind: native
category: CAM
status: experimental
confidence: verified
---

# SetCamDofParams

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a depth-of-field settings record to a scripted camera.

```lua
SetCamDofParams(camera: Cam, dofSettings: bytes[32]): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `dofSettings` (bytes[32]): Six focus values followed by five flags.

## Returns

No return value.

## Notes

Client only.

See also: SetCamFocusDistance, SetCamNearClip, SetCamFarClip
