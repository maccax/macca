---
name: SetPhotoModeLightPreset
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPhotoModeLightPreset

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a preset to a photo mode light.

```lua
SetPhotoModeLightPreset(lightSlot: uint32, presetIndex: uint32): void
```

## Parameters

- `lightSlot` (uint32): Zero-based index in the allocated light array.
- `presetIndex` (uint32): Preset index from zero through the smaller of 255 and the preset count minus one.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPhotoModeLightPreset(lightSlot, presetIndex)
```
