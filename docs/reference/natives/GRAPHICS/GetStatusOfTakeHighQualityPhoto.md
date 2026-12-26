---
name: GetStatusOfTakeHighQualityPhoto
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetStatusOfTakeHighQualityPhoto

Reads the status of a high-quality photo capture request.

```lua
GetStatusOfTakeHighQualityPhoto(): integer
```

## Returns

Operation status code. The value 1 occurs during the operation check. The full state enumeration is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetStatusOfTakeHighQualityPhoto())
```

See also: FreeMemoryForHighQualityPhoto, QueueOperationToCreateSortedListOfPhotos, GetCurrentNumberOfLocalPhotos, GetStatusOfSortedListOperation
