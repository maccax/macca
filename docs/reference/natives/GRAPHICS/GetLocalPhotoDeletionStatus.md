---
name: GetLocalPhotoDeletionStatus
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# GetLocalPhotoDeletionStatus

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks local photo removal. 1 means pending, 0 means absent and 2 means still present with no pending request.

```lua
GetLocalPhotoDeletionStatus(photoId: integer): uint32
```

## Parameters

- `photoId` (integer): Identifier from the sorted photo list.

## Returns

Checks local photo removal. 1 means pending, 0 means absent and 2 means still present with no pending request.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- photoId: identifier from the sorted photo list
print(GetLocalPhotoDeletionStatus(photoId))
```
