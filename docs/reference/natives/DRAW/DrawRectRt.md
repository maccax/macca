---
name: DrawRectRt
kind: native
category: DRAW
status: stable
confidence: strong
---

# DrawRectRt

Draws a coloured rectangle on the specified render target.

```lua
DrawRectRt(renderTargetSlot: integer, x: number, y: number, width: number, height: number, heading: number, red: integer, green: integer, blue: integer, alphaByte: integer): void
```

## Parameters

- `renderTargetSlot` (integer): Use -1 for ordinary on-screen drawing or supply an existing render-target slot.
- `x` (number): Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
- `y` (number): Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
- `width` (number): Horizontal size in target-relative units. A value of 1 spans the target width.
- `height` (number): Vertical size in target-relative units. A value of 1 spans the target height.
- `heading` (number): In-plane rotation angle in degrees.
- `red` (integer): Red intensity in byte units, 0-255.
- `green` (integer): Green intensity in byte units, 0-255.
- `blue` (integer): Blue intensity in byte units, 0-255.
- `alphaByte` (integer): Opacity in byte units, 0 transparent and 255 opaque.

## Returns

No return value.

## Notes

Client only. Repeat on every frame while the effect is required. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DrawRectRt(0, 1.0, 1.0, 1.0, 1.0, 1.0, 0, 0, 0, 0)
```

See also: GetColorFromName, SetLightsColorForEntity, DrawSpriteUv, SetTextRenderId
