---
name: GetCurrentNumberOfLocalPhotos
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetCurrentNumberOfLocalPhotos

Counts the local photos known to the photo system.

```lua
GetCurrentNumberOfLocalPhotos(): integer
```

## Returns

Number of photos in the local collection.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetStatusOfSortedListOperation, BeginTakeHighQualityPhoto
