---
name: BeginTakeHighQualityPhoto
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BeginTakeHighQualityPhoto())
```

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
