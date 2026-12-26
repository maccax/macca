---
name: GetPhotoModeLightType
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPhotoModeLightType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the type code of a photo mode light.

```lua
GetPhotoModeLightType(lightIndex: uint32): integer
```

## Parameters

- `lightIndex` (uint32): Live light index returned at creation.

## Returns

Reads the type code of a photo mode light.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightIndex: live light index returned at creation
print(GetPhotoModeLightType(lightIndex))
```
