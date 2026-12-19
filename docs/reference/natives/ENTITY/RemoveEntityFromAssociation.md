---
name: RemoveEntityFromAssociation
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# RemoveEntityFromAssociation

Removes a matching entry from a shared association list and processes the entity reference.

```lua
RemoveEntityFromAssociation(packedId: int64, entity: Entity): void
```

## Parameters

- `packedId` (int64): Identifier passed in packed form. The full field layout is unresolved.
- `entity` (Entity): World entity reference.

## Returns

No return value.

## Notes

Experimental client call.
