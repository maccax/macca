---
name: GetPhotoModeLightRadius
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetPhotoModeLightRadius

Reads the stored radius of a photo mode light.

```lua
GetPhotoModeLightRadius(lightIndex: uint32): number
```

## Parameters

- `lightIndex` (uint32): Live light index returned at creation.

## Returns

Reads the stored radius of a photo mode light.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightIndex: live light index returned at creation
print(GetPhotoModeLightRadius(lightIndex))
```
