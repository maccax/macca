---
name: DoesPhotoModeLightUseWeights
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# DoesPhotoModeLightUseWeights

Checks whether both weights should scale the interpolated photo mode light level.

```lua
DoesPhotoModeLightUseWeights(presetIndex: uint32): boolean
```

## Parameters

- `presetIndex` (uint32): Existing preset index, low byte only.

## Returns

Boolean result of the test.
