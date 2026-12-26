---
name: CreatePerspectiveView
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# CreatePerspectiveView

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a perspective view with a position, direction and clipping planes. Returns a view reference.

```lua
CreatePerspectiveView(position: vector3, direction: vector3, fieldOfView: number, nearClip: number, farClip: number): int64
```

## Parameters

- `position` (vector3): World position on all three axes.
- `direction` (vector3): Nonzero viewing direction, normalized during processing.
- `fieldOfView` (number): Field of view in degrees, 40 observed.
- `nearClip` (number): Positive near clipping distance.
- `farClip` (number): Far clipping distance greater than the near distance.

## Returns

Creates a perspective view with a position, direction and clipping planes. Returns a view reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local here = GetEntityCoords(PlayerPedId())
print(CreatePerspectiveView(here, vector3(0.0, 1.0, 0.0), 50.0, 0.1, 500.0))
```
