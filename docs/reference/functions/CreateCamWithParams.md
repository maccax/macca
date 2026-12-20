---
name: CreateCamWithParams
kind: function
category: CAMERA
status: stable
confidence: verified
---

# CreateCamWithParams

Creates a script camera with its place and its rotation.

```lua
CreateCamWithParams(kind: string, x: number, y: number, z: number, rx: number, ry: number, rz: number, fov: number, active: boolean, order?: integer): integer
```

## Parameters

- `kind` (string): The kind of camera: DEFAULT_SCRIPTED_CAMERA.
- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `rx` (number): Pitch, in degrees.
- `ry` (number): Roll, in degrees.
- `rz` (number): Heading, in degrees.
- `fov` (number): Field of view, in degrees.
- `active` (boolean): true: active at once.
- `order` (integer): Rotation order, 2 by default.

## Returns

The camera.

## Notes

Client only. Degrees here, like in the previous game. SetCamRot and GetCamRot are those of the game, in radians. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local cam = CreateCamWithParams('DEFAULT_SCRIPTED_CAMERA', 0.0, 0.0, 50.0, -30.0, 0.0, 90.0, 50.0, true, 2)
```

See also: CreateCam, GetCamRot
