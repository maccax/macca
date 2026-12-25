---
name: GetPhotoModeLightPresetKey
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetPhotoModeLightPresetKey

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
