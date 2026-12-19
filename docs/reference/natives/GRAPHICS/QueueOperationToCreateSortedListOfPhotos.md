---
name: QueueOperationToCreateSortedListOfPhotos
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(QueueOperationToCreateSortedListOfPhotos())
```

See also: FreeMemoryForHighQualityPhoto, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation, BeginTakeHighQualityPhoto
