---
name: DrawSphere
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawSphere

Draws a ball in the world, for this frame.

```lua
DrawSphere(x: number, y: number, z: number, radius: number, r: integer, g: integer, b: integer, opacity: number): void
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `radius` (number): Radius in metres.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `opacity` (number): From 0 (invisible) to 1.

## Returns

No return value.

## Notes

Client only. To call at every frame. Walls, vehicles and people hide it. A vector3 can replace three numbers. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
DrawSphere(GetEntityCoords(PlayerPedId()), 3.0, 255, 255, 255, 0.35)
```

See also: DrawMarker, DrawBox
