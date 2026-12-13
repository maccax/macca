---
name: GetStatusOfSortedListOperation
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetStatusOfSortedListOperation

Reads the status of the sorted photo-list operation.

```lua
GetStatusOfSortedListOperation(): integer
```

## Returns

Operation status code. The value 1 occurs during the operation check. The full state enumeration is unconfirmed.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, BeginTakeHighQualityPhoto
