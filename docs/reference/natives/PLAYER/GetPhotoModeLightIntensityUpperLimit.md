---
name: GetPhotoModeLightIntensityUpperLimit
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightIntensityUpperLimit

Returns the end value of the photo mode light range before applying weights.

```lua
GetPhotoModeLightIntensityUpperLimit(presetIndex: uint32): number
```

## Parameters

- `presetIndex` (uint32): Existing preset index, low byte only.

## Returns

Single-precision result. Units are not known yet.
