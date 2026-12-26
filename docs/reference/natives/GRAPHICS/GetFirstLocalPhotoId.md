---
name: GetFirstLocalPhotoId
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetFirstLocalPhotoId

Returns the first photo identifier matching the current local filter or zero when there is no match.

```lua
GetFirstLocalPhotoId(): integer
```

## Returns

The first photo ID matching the local filter, or 0 if none matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetFirstLocalPhotoId())
```
