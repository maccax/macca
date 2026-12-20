---
name: DrawMarker
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawMarker

Draws a marker in the world, for this frame.

```lua
DrawMarker(type: integer, x: number, y: number, z: number, dirX: number, dirY: number, dirZ: number, rotX: number, rotY: number, rotZ: number, scaleX: number, scaleY: number, scaleZ: number, r: integer, g: integer, b: integer, a: integer, bob: boolean, faceCamera: boolean, p19: integer, rotate: boolean, textureDict?: string, textureName?: string, drawOnEnts: boolean): void
```

## Parameters

- `type` (integer): The shape: 0 a cone pointing down, 1 a cylinder, 2 and 3 a chevron, 6 a standing ring, 10 to 19 the digits 0 to 9, 20 to 22 one to three chevrons, 23 a flat disc, 25 a flat ring, 26 a ring with an arrow, 27 a split ring, 28 a ball. Any other number draws the cone.
- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `dirX` (number): Where its top points; 0, 0, 0 to use the rotation.
- `dirY` (number): The same, along y.
- `dirZ` (number): The same, along z.
- `rotX` (number): Rotation in degrees.
- `rotY` (number): Rotation in degrees.
- `rotZ` (number): Rotation in degrees.
- `scaleX` (number): Width in metres.
- `scaleY` (number): Depth in metres.
- `scaleZ` (number): Height in metres.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.
- `bob` (boolean): true: it goes up and down.
- `faceCamera` (boolean): true: it turns towards the camera.
- `p19` (integer): Read and ignored: 2.
- `rotate` (boolean): true: it spins.
- `textureDict` (string): Read and ignored.
- `textureName` (string): Read and ignored.
- `drawOnEnts` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. To call at every frame. Walls, vehicles and people hide it. The shapes are ours, close to those of the previous game. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local at = vector3(120.0, -40.0, 8.0)
CreateThread(function()
    while true do
        local near = #(GetEntityCoords(PlayerPedId()) - at) < 50.0
        if near then
            DrawMarker(1, at.x, at.y, at.z - 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 1.5, 1.0, 255, 200, 0, 120, false, false, 2, false, nil, nil, false)
        end
        Wait(near and 0 or 500)
    end
end)
```

See also: DrawLine, DrawBox, DrawSphere, DrawPoly
