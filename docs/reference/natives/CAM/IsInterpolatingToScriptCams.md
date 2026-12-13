---
name: IsInterpolatingToScriptCams
kind: native
category: CAM
status: experimental
confidence: verified
---

# IsInterpolatingToScriptCams

Checks whether the rendered view is interpolating toward scripted cameras.

```lua
IsInterpolatingToScriptCams(): boolean
```

## Returns

True if the rendered view is interpolating toward scripted cameras.

## Notes

Client only.

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingFromScriptCams, IsCamInterpolating
