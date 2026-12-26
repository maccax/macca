---
name: GetPhotoModeLightPresetKey
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetPhotoModeLightPresetKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the key of a photo mode light preset.

```lua
GetPhotoModeLightPresetKey(presetIndex: uint32): Hash
```

## Parameters

- `presetIndex` (uint32): Valid index of a loaded preset.

## Returns

Returns the key of a photo mode light preset.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- presetIndex: valid index of a loaded preset
print(GetPhotoModeLightPresetKey(presetIndex))
```
