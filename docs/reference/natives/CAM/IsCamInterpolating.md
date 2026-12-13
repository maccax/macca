---
name: IsCamInterpolating
kind: native
category: CAM
status: experimental
confidence: strong
---

# IsCamInterpolating

Checks whether a scripted camera is interpolating.

```lua
IsCamInterpolating(camera: Cam): boolean
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

True if a scripted camera is interpolating.

## Notes

Client only.

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingFromScriptCams, IsInterpolatingToScriptCams
