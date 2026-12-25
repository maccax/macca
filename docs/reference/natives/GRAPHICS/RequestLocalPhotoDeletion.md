---
name: RequestLocalPhotoDeletion
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RequestLocalPhotoDeletion

Requests removal of both variants of a local photo. True means both requests were accepted. Removal may still be pending.

```lua
RequestLocalPhotoDeletion(photoId: integer): boolean
```

## Parameters

- `photoId` (integer): Identifier from the sorted photo list.

## Returns

Requests removal of both variants of a local photo. True means both requests were accepted. Removal may still be pending.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- photoId: identifier from the sorted photo list
print(RequestLocalPhotoDeletion(photoId))
```
