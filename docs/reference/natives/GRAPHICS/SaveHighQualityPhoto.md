---
name: SaveHighQualityPhoto
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SaveHighQualityPhoto

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests saving the captured high-quality photo to the local gallery.

```lua
SaveHighQualityPhoto(): boolean
```

## Returns

Whether the save request was accepted. Completion is reported separately.

## Notes

Saving can change the local gallery.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
