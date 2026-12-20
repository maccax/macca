---
name: CreateCam
kind: function
category: CAMERA
status: stable
confidence: verified
---

# CreateCam

Creates a script camera.

```lua
CreateCam(kind: string, active: boolean): integer
```

## Parameters

- `kind` (string): The kind of camera: DEFAULT_SCRIPTED_CAMERA.
- `active` (boolean): true: active at once.

## Returns

The camera.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local cam = CreateCam('DEFAULT_SCRIPTED_CAMERA', true)
SetCamCoord(cam, GetEntityCoords(PlayerPedId()) + vector3(3.0, 3.0, 1.5))
PointCamAtCoord(cam, GetEntityCoords(PlayerPedId()))
RenderScriptCams(true, false, 0, true, true)
```

See also: CreateCamWithParams, SetCamCoord, PointCamAtCoord, RenderScriptCams, DestroyCam
