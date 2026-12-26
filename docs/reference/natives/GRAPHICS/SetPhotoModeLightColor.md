---
name: SetPhotoModeLightColor
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# SetPhotoModeLightColor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the RGB color of a photo-mode light. The three channels are rounded and saturated to bytes and alpha is fixed at 255.

```lua
SetPhotoModeLightColor(slot: uint32, color: vector3): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `color` (vector3): Normalized red, green and blue components, conventionally 0 through 1. Alpha is set to 1 before packing.

## Returns

No return value.
