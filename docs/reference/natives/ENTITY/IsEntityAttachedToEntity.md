---
name: IsEntityAttachedToEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAttachedToEntity

Tests whether the child is attached to the specified parent.

```lua
IsEntityAttachedToEntity(child: Entity, parent: Entity): boolean
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.
- `parent` (Entity): Handle of the entity that carries the child.

## Returns

True if the child is attached to the specified parent.

## Notes

Client only.
