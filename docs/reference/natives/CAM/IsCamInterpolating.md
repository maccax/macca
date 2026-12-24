---
name: IsCamInterpolating
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- wait until the camera has arrived
local function untilArrived(cam)
    while IsCamInterpolating(cam) do Wait(0) end
end
```

See also: StopRenderingScriptCamsUsingCatchUp, IsInterpolatingFromScriptCams, IsInterpolatingToScriptCams
