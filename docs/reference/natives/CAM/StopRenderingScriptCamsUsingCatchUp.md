---
name: StopRenderingScriptCamsUsingCatchUp
kind: native
category: CAM
status: stable
confidence: strong
---

# StopRenderingScriptCamsUsingCatchUp

Leaves a scripted camera: the camera of the game starts from its place and catches up.

```lua
StopRenderingScriptCamsUsingCatchUp(catchUpOption: boolean, catchUpValue: number, blendMode: integer, finalOption: boolean = false): void
```

## Parameters

- `catchUpOption` (boolean): Chooses between two ways back to the camera of the game; the difference is not confirmed.
- `catchUpValue` (number): Setting of the transition, unit not confirmed; 0.0 works.
- `blendMode` (integer): Kind of transition; 0 works, the game gives 31.
- `finalOption` (boolean): Not confirmed; the game gives true.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. Right after the player was moved, about one time in seven, the camera comes back tilted far up, against the player: call ResetGameplayCamPitch just after (seen on 25/12/2026).

## Example

```lua
local cam = CreateCamera('DEFAULT_SCRIPTED_CAMERA', true)
RenderScriptCams(true)
Wait(3000)
StopRenderingScriptCamsUsingCatchUp(true, 0.0, 0, true)
DestroyCam(cam)
```

See also: RenderScriptCams, CreateCamera, DestroyCam, SetGameplayCamRelativeHeading, ResetGameplayCamPitch
