---
name: IsPhotoModeLightEnabled
kind: native
category: MISC
status: experimental
confidence: strong
---

# IsPhotoModeLightEnabled

Reads the enabled state of the light, 0 off and 1 on.

```lua
IsPhotoModeLightEnabled(lightIndex: uint32): uint32
```

## Parameters

- `lightIndex` (uint32): Live light index returned at creation.

## Returns

Reads the enabled state of the light, 0 off and 1 on.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightIndex: live light index returned at creation
print(IsPhotoModeLightEnabled(lightIndex))
```
