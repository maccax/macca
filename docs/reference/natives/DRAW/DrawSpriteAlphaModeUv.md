---
name: DrawSpriteAlphaModeUv
kind: native
category: DRAW
status: stable
confidence: strong
---

# DrawSpriteAlphaModeUv

Draws a texture region with 64-bit identifiers and an explicit alpha scaling mode.

```lua
DrawSpriteAlphaModeUv(textureHash: int64, dictionary: Hash64, x: number, y: number, width: number, height: number, heading: number, red: integer, green: integer, blue: integer, alphaByte: integer, alphaScaleMode: integer, u1: number, v1: number, u2: number, v2: number): void
```

## Parameters

- `textureHash` (int64): Identifier of the texture within its dictionary. Preserve the declared bit width.
- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).
- `x` (number): Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
- `y` (number): Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
- `width` (number): Horizontal size in target-relative units. A value of 1 spans the target width.
- `height` (number): Vertical size in target-relative units. A value of 1 spans the target height.
- `heading` (number): In-plane rotation angle in degrees.
- `red` (integer): Red intensity in byte units, 0-255.
- `green` (integer): Green intensity in byte units, 0-255.
- `blue` (integer): Blue intensity in byte units, 0-255.
- `alphaByte` (integer): Opacity in byte units, 0 transparent and 255 opaque.
- `alphaScaleMode` (integer): Use 0 for unscaled alpha. Modes 1 and 2 multiply it by two different display factors. Other values follow the unscaled path.
- `u1` (number): Horizontal texture coordinate at the first corner, normally 0-1.
- `v1` (number): Vertical texture coordinate at the first corner, normally 0-1.
- `u2` (number): Horizontal texture coordinate at the opposite corner, normally 0-1.
- `v2` (number): Vertical texture coordinate at the opposite corner, normally 0-1.

## Returns

No return value.

## Notes

Client only. Use an exactly representable numeric value for each 64-bit identifier. Repeat on every frame while the effect is required. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. A positive heading turns it counter-clockwise. The turn is made in fractions of the screen, so on a wide screen a turned shape leans out of square. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
DrawSpriteAlphaModeUv(0, 0, 1.0, 1.0, 1.0, 1.0, 1.0, 247, 86, 145, 255, 0, 1.0, 1.0, 1.0, 1.0)
```

See also: DrawRectRt, DrawSpriteUv, SetTextRenderId, DrawSpriteHash64Uv
