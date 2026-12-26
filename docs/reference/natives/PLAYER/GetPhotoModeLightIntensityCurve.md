---
name: GetPhotoModeLightIntensityCurve
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightIntensityCurve

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the curve index used to convert the photo mode light setting to an interpolated level.

```lua
GetPhotoModeLightIntensityCurve(presetIndex: uint32): integer
```

## Parameters

- `presetIndex` (uint32): Existing preset index, low byte only.

## Returns

Signed 32-bit result.
