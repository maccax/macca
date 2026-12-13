---
name: IsInterpolatingFromScriptCams
kind: native
category: CAM
status: experimental
confidence: verified
---

# IsInterpolatingFromScriptCams

Checks whether the rendered view is interpolating away from scripted cameras.

```lua
IsInterpolatingFromScriptCams(): boolean
```

## Returns

True if the rendered view is interpolating away from scripted cameras.

## Notes

Client only.

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingToScriptCams, IsCamInterpolating
