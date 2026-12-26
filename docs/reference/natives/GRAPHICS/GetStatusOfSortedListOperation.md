---
name: GetStatusOfSortedListOperation
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetStatusOfSortedListOperation

Reads the status of the sorted photo-list operation.

```lua
GetStatusOfSortedListOperation(): integer
```

## Returns

Operation status code. The value 1 occurs during the operation check. The full state enumeration is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetStatusOfSortedListOperation())
```

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, BeginTakeHighQualityPhoto
