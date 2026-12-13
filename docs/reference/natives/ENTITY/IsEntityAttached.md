---
name: IsEntityAttached
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAttached

Tests whether the entity has an attachment parent.

```lua
IsEntityAttached(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has an attachment parent.

## Notes

Client only.

See also: DetachEntity, DeleteCarriable, AttachEntityToEntity
