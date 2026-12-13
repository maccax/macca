---
name: BeginTakeHighQualityPhoto
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# BeginTakeHighQualityPhoto

Starts a high-quality photo capture.

```lua
BeginTakeHighQualityPhoto(): boolean
```

## Returns

Boolean result of the capture request. Poll the capture status for completion.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
