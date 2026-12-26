---
name: GetLocalPhotoDeletionStatus
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# GetLocalPhotoDeletionStatus

Checks local photo removal. 1 means pending, 0 means absent and 2 means still present with no pending request.

```lua
GetLocalPhotoDeletionStatus(photoId: integer): uint32
```

## Parameters

- `photoId` (integer): Identifier from the sorted photo list.

## Returns

0 if absent, 1 if deletion is pending, or 2 if present with no pending request.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLocalPhotoDeletionStatus(0))
```
