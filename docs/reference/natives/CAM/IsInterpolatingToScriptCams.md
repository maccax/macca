---
name: IsInterpolatingToScriptCams
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsInterpolatingToScriptCams())
```

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingFromScriptCams, IsCamInterpolating
