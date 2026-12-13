---
name: QueueOperationToCreateSortedListOfPhotos
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# QueueOperationToCreateSortedListOfPhotos

Queues construction of a sorted list of local photos.

```lua
QueueOperationToCreateSortedListOfPhotos(): boolean
```

## Returns

Whether the photo-list request was accepted.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation, BeginTakeHighQualityPhoto
