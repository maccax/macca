---
name: SetPhotoModeLightPerpendicularAxis
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# SetPhotoModeLightPerpendicularAxis

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates an orientation vector of a photo-mode light.

```lua
SetPhotoModeLightPerpendicularAxis(slot: uint32, axis: vector3): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `axis` (vector3): Vector perpendicular to the direction of the light.

## Returns

No return value.
