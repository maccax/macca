---
name: IsEntityFullyLooted
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityFullyLooted

Tests whether the entity has been fully looted.

```lua
IsEntityFullyLooted(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has been fully looted.

## Notes

Client only.

See also: IsMapEntityPinned, UnpinMapEntity
