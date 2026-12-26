---
name: ReleaseMarker
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# ReleaseMarker

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of a marker. The result is always 1 even if no marker matches.

```lua
ReleaseMarker(markerNumber: integer): int64
```

## Parameters

- `markerNumber` (integer): Marker ID obtained when registering it.

## Returns

Requests removal of a marker. The result is always 1 even if no marker matches.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleaseMarker(markerNumber)
```
