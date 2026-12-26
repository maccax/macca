---
name: UpdatePerspectiveView
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# UpdatePerspectiveView

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates an existing view's position, orientation and projection.

```lua
UpdatePerspectiveView(view: int64, position: vector3, direction: vector3, fieldOfView: number, nearClip: number, farClip: number): void
```

## Parameters

- `view` (int64): Reference returned at creation.
- `position` (vector3): World position on all three axes.
- `direction` (vector3): Nonzero viewing direction, normalized during processing.
- `fieldOfView` (number): Field of view in degrees, 40 observed.
- `nearClip` (number): Positive near clipping distance.
- `farClip` (number): Far clipping distance greater than the near distance.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local here = GetEntityCoords(PlayerPedId())
local view = CreatePerspectiveView(here, vector3(0.0, 1.0, 0.0), 50.0, 0.1, 500.0)
UpdatePerspectiveView(view, here, vector3(1.0, 0.0, 0.0), 50.0, 0.1, 500.0)
```
