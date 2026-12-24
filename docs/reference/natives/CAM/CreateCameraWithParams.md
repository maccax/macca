---
name: CreateCameraWithParams
kind: native
category: CAM
status: stable
confidence: strong
---

# CreateCameraWithParams

Creates a scripted camera with a given transform, field of view and initial activation state.

```lua
CreateCameraWithParams(cameraType: Hash, position: vector3, rotation: vector3, fov: number, active: boolean, rotationOrder: integer): Cam
```

## Parameters

- `cameraType` (Hash): Camera class name or hash. DEFAULT_SCRIPTED_CAMERA has hash 0x019286A9.
- `position` (vector3): World position in metres, in x, y, z order.
- `rotation` (vector3): Euler rotation in degrees about x, y and z.
- `fov` (number): Initial field of view in degrees. Examples include 45° and 65°.
- `active` (boolean): Whether to activate the new camera immediately.
- `rotationOrder` (integer): Euler axis-order selector. Mode 2 is used for script cameras.

## Returns

Camera handle. Check it with DoesCamExist before use.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a camera above the player, tilted down by 45 degrees
local at = GetEntityCoords(PlayerPedId())
local cam = CreateCameraWithParams('DEFAULT_SCRIPTED_CAMERA', at + vector3(0.0, -5.0, 5.0), vector3(-45.0, 0.0, 0.0), 50.0, true, 2)
print(DoesCamExist(cam))
```

See also: SetCamFov, SetCamParams, GetCamFov, SetCamActiveWithInterp
