---
name: GetPinnedMapEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetPinnedMapEntity

Returns the entity associated with a ready map pin, or 0 if unavailable.

```lua
GetPinnedMapEntity(pin: integer): Entity
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

The entity associated with a ready map pin, or 0 if unavailable.

## Notes

Client only.

See also: UnpinMapEntity, IsMapEntityPinned, PinClosestMapEntity
