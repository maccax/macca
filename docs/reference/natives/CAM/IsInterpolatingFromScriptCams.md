---
name: IsInterpolatingFromScriptCams
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsInterpolatingFromScriptCams())
```

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingToScriptCams, IsCamInterpolating
