---
name: SetPhotoModeLightSecondaryWeight
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetPhotoModeLightSecondaryWeight

Sets the second scalar weight of a photo-mode light.

```lua
SetPhotoModeLightSecondaryWeight(slot: uint32, weight: number): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `weight` (number): Floating-point light weight for this slot. The useful range is unknown.

## Returns

No return value.
