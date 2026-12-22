---
name: GetPhotoModeLightPosition
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPhotoModeLightPosition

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
