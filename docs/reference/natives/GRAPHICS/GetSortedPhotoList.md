---
name: GetSortedPhotoList
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetSortedPhotoList

Writes a managed reference to the sorted list of photo identifiers.

```lua
GetSortedPhotoList(): int64
```

## Returns

A managed reference to the sorted list of photo IDs.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSortedPhotoList())
```
