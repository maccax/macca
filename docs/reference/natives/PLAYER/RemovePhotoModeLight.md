---
name: RemovePhotoModeLight
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# RemovePhotoModeLight

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
