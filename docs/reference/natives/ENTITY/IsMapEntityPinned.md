---
name: IsMapEntityPinned
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsMapEntityPinned

Tests whether the map pin has reached the state in which its entity can be retrieved.

```lua
IsMapEntityPinned(pin: integer): boolean
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

True if the map pin has reached the state in which its entity can be retrieved.

## Notes

Client only.

See also: UnpinMapEntity, GetPinnedMapEntity, PinClosestMapEntity
