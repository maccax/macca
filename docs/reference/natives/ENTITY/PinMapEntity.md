---
name: PinMapEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# PinMapEntity

Returns a map pin for this entity.

```lua
PinMapEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

A map pin for this entity.

## Notes

Client only.

See also: UnpinMapEntity, IsMapEntityPinned, GetPinnedMapEntity
