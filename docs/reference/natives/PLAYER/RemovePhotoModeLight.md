---
name: RemovePhotoModeLight
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# RemovePhotoModeLight

Marks the light for removal and returns the remaining count. Removing the same slot again does not lower the count.

```lua
RemovePhotoModeLight(lightSlot: uint32): uint32
```

## Parameters

- `lightSlot` (uint32): Zero-based index in the allocated light array.

## Returns

Marks the light for removal and returns the remaining count. Removing the same slot again does not lower the count.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemovePhotoModeLight(lightSlot)
```
