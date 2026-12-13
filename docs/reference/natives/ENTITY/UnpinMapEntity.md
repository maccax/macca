---
name: UnpinMapEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# UnpinMapEntity

Releases a map pin obtained by this script.

```lua
UnpinMapEntity(pin: integer): void
```

## Parameters

- `pin` (integer): Integer pin returned by PinMapEntity or PinClosestMapEntity. Keep it until release.

## Returns

No return value.

## Notes

Client only.

See also: IsMapEntityPinned, GetPinnedMapEntity, PinClosestMapEntity
