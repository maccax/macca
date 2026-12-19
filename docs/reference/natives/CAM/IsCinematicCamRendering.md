---
name: IsCinematicCamRendering
kind: native
category: CAM
status: stable
confidence: verified
---

# IsCinematicCamRendering

Tells whether the cinematic camera of the game is showing the view.

```lua
IsCinematicCamRendering(): boolean
```

## Returns

true when the cinematic camera shows the view, otherwise false.

## Notes

Client only. Seen in game on 19/12/2026.

## Example

```lua
if IsCinematicCamRendering() then print('cinematic camera') end
```

See also: StopRenderingScriptCamsUsingCatchUp, GetFinalRenderedCamCoord
