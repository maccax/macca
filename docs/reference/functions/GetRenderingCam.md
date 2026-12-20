---
name: GetRenderingCam
kind: function
category: CAMERA
status: stable
confidence: verified
---

# GetRenderingCam

Gives the script camera that makes the picture, whoever created it.

```lua
GetRenderingCam(): integer
```

## Returns

Its number, or -1 when the picture is the one of the game.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if GetRenderingCam() == -1 then print("the camera of the game") end
```

See also: RenderScriptCams, CreateCam
