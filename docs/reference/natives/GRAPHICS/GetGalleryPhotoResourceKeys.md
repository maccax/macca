---
name: GetGalleryPhotoResourceKeys
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetGalleryPhotoResourceKeys

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds two resource keys for the selected photo.

```lua
GetGalleryPhotoResourceKeys(galleryIndex: integer, alternate: boolean): bytes[16]
```

## Parameters

- `galleryIndex` (integer): Valid local photo index.
- `alternate` (boolean): Selects the alternate calculation.

## Returns

Builds two resource keys for the selected photo.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- galleryIndex: valid local photo index
print(GetGalleryPhotoResourceKeys(galleryIndex, true))
```
