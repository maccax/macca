---
name: GetStatusOfTakeHighQualityPhoto
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetStatusOfTakeHighQualityPhoto

Reads the status of a high-quality photo capture request.

```lua
GetStatusOfTakeHighQualityPhoto(): integer
```

## Returns

Operation status code. The value 1 occurs during the operation check. The full state enumeration is unconfirmed.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
