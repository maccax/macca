---
name: AddDispatchSpawnBlockingArea
kind: native
category: MISC
status: experimental
confidence: strong
---

# AddDispatchSpawnBlockingArea

Creates a dispatch spawn exclusion from a volume. Failure can return -1.

```lua
AddDispatchSpawnBlockingArea(volume: integer): integer
```

## Parameters

- `volume` (integer): Handle of a world volume, as returned by a volume creation call.

## Returns

Exclusion slot 0 to 15, or -1 for an unresolved volume or a full slot table.

## Notes

Client only.
