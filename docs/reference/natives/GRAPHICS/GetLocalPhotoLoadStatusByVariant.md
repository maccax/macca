---
name: GetLocalPhotoLoadStatusByVariant
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetLocalPhotoLoadStatusByVariant

Reads photo variant loading status. Zero means ready, 1 means pending and 2 means missing or unavailable.

```lua
GetLocalPhotoLoadStatusByVariant(photoId: integer, alternate: boolean): integer
```

## Parameters

- `photoId` (integer): Identifier from the sorted photo list.
- `alternate` (boolean): True for the alternate variant, false for the base variant.

## Returns

0 for a ready variant, 1 for pending loading, or 2 for a missing or unavailable variant.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLocalPhotoLoadStatusByVariant(0, true))
```
