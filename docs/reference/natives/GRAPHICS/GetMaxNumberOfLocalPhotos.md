---
name: GetMaxNumberOfLocalPhotos
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# GetMaxNumberOfLocalPhotos

Returns 32, the apparent limit for local photos.

```lua
GetMaxNumberOfLocalPhotos(): integer
```

## Returns

Returns 32.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMaxNumberOfLocalPhotos())
```
