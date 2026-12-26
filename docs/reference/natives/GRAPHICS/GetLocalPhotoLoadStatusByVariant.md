---
name: GetLocalPhotoLoadStatusByVariant
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetLocalPhotoLoadStatusByVariant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads photo variant loading status. Zero means ready, 1 means pending and 2 means missing or unavailable.

```lua
GetLocalPhotoLoadStatusByVariant(photoId: integer, alternate: boolean): integer
```

## Parameters

- `photoId` (integer): Identifier from the sorted photo list.
- `alternate` (boolean): True for the alternate variant, false for the base variant.

## Returns

Reads photo variant loading status. Zero means ready, 1 means pending and 2 means missing or unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- photoId: identifier from the sorted photo list
print(GetLocalPhotoLoadStatusByVariant(photoId, true))
```
