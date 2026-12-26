---
name: GetStatusOfSaveHighQualityPhoto
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetStatusOfSaveHighQualityPhoto

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the status of a high-quality photo save request.

```lua
GetStatusOfSaveHighQualityPhoto(): integer
```

## Returns

Operation status code. The value 1 occurs during the operation check. The full state enumeration is not confirmed yet.

## Notes

Client only.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
