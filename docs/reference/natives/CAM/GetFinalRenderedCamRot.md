---
name: GetFinalRenderedCamRot
kind: native
category: CAM
status: stable
confidence: verified
---

# GetFinalRenderedCamRot

Reads Euler angles for the final rendered camera.

```lua
GetFinalRenderedCamRot(rotationOrder: integer): vector3
```

## Parameters

- `rotationOrder` (integer): Euler axis-order selector. Mode 2 is used for script cameras. Seen in the game: 2.

## Returns

Euler angles of the rendered view in degrees, in the requested order.

## Notes

Client only. Seen in game on 18/12/2026: camera rotations read in game with the order 2 are right. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local rotation = GetFinalRenderedCamRot(2)
```

See also: GetFinalRenderedCamCoord, IsCinematicCamRendering, IsFirstPersonAimCamActive, IsAimCamActive
