---
name: GetPhotoModeLightPresetIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPhotoModeLightPresetIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the preset index stored for a photo mode light.

```lua
GetPhotoModeLightPresetIndex(lightIndex: uint32): uint32
```

## Parameters

- `lightIndex` (uint32): Live light index returned at creation.

## Returns

Reads the preset index stored for a photo mode light.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightIndex: live light index returned at creation
print(GetPhotoModeLightPresetIndex(lightIndex))
```
