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

- `render` (boolean): true uses the active script camera, false returns to gameplay rendering.
- `ease` (boolean): true blends between views, false switches immediately. Default is false.
- `durationMs` (integer): Transition duration in milliseconds when easing is enabled. Default is 3000.
- `easePosition` (boolean): true includes position in the interpolation. The exact blend curve is unconfirmed. Default is true.
- `option` (boolean): Additional option. Its gameplay effect remains unknown. Default is false.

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
