---
name: GetFinalRenderedCamCoord
kind: native
category: CAM
status: stable
confidence: verified
---

# GetFinalRenderedCamCoord

Reads the world position of the camera that supplies the final rendered view.

```lua
GetFinalRenderedCamCoord(): vector3
```

## Returns

Final camera world position in metres.

## Notes

Client only. Seen in game on 18/12/2026: camera positions read in game are right.

## Example

```lua
local position = GetFinalRenderedCamCoord()
```

See also: GetFinalRenderedCamRot, IsCinematicCamRendering, IsFirstPersonAimCamActive, IsAimCamActive
