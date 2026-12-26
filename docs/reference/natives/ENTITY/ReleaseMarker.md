---
name: ReleaseMarker
kind: native
category: ENTITY
status: stable
confidence: verified
---

# ReleaseMarker

Requests removal of a marker. The result is always 1 even if no marker matches.

```lua
ReleaseMarker(markerNumber: integer): int64
```

## Parameters

- `markerNumber` (integer): Marker ID obtained when registering it.

## Returns

Always 1, even if no marker matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ReleaseMarker(0))
```
