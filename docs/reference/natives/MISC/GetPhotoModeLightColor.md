---
name: GetPhotoModeLightColor
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetPhotoModeLightColor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads red, green, blue and alpha as four floats from 0 to 1.

```lua
GetPhotoModeLightColor(lightIndex: uint32): bytes[16]
```

## Parameters

- `lightIndex` (uint32): Live light index returned at creation.

## Returns

Reads red, green, blue and alpha as four floats from 0 to 1.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightIndex: live light index returned at creation
print(GetPhotoModeLightColor(lightIndex))
```
