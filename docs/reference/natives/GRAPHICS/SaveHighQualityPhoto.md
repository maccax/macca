---
name: SaveHighQualityPhoto
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SaveHighQualityPhoto

Requests saving the captured high-quality photo to the local gallery.

```lua
SaveHighQualityPhoto(): boolean
```

## Returns

Whether the save request was accepted. Completion is reported separately.

## Notes

Saving can change the local gallery.

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
