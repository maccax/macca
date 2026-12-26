---
name: RenderScriptCams
kind: native
category: CAM
status: stable
confidence: verified
---

# RenderScriptCams

Switches between the active script camera and the gameplay camera, optionally blending over time.

```lua
RenderScriptCams(render: boolean, ease: boolean = false, durationMs: integer = 3000, easePosition: boolean = true, option: boolean = false): void
```

## Parameters

- `render` (boolean): True requests the active script camera. False returns the view to gameplay.
- `ease` (boolean, false by default): true moves from one view to the other in durationMs; false switches at once.
- `durationMs` (integer, 3000 by default): Blend duration in milliseconds when enabled. Negative values become zero.
- `easePosition` (boolean, true by default): Controls whether position should blend. The curve is not confirmed yet.
- `option` (boolean, false by default): Only when going back to the game's view: true forgets the current request and goes straight back.

## Returns

No return value.

## Notes

Client only. The game can take the view back later (seen once in a scene): while your camera should show, check IsCamRendering and call SetCamActive and RenderScriptCams again when it is false.

## Example

```lua
local function showScriptCamera(cam)
    SetCamActive(cam, true)
    RenderScriptCams(true, true, 500, true, false)
end
```

See also: CreateCamera, IsCamRendering
