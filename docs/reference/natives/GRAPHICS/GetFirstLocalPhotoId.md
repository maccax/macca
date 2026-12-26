---
name: GetFirstLocalPhotoId
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetFirstLocalPhotoId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the first photo identifier matching the current local filter or zero when there is no match.

```lua
GetFirstLocalPhotoId(): integer
```

## Returns

Returns the first photo identifier matching the current local filter or zero when there is no match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetFirstLocalPhotoId())
```
