---
name: GetPhotoModeLightPosition
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the position of the photo mode light.

```lua
GetPhotoModeLightPosition(lightSlot: uint32): vector3
```

## Parameters

- `lightSlot` (uint32): Zero-based index in the allocated light array.

## Returns

Returns the position of the photo mode light.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPhotoModeLightPosition(lightSlot)
```
