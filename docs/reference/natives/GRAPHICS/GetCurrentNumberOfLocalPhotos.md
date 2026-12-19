---
name: GetCurrentNumberOfLocalPhotos
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentNumberOfLocalPhotos())
```

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetStatusOfSortedListOperation, BeginTakeHighQualityPhoto
