---
name: RemoveEntityTag
kind: native
category: PED
status: experimental
confidence: strong
---

# RemoveEntityTag

Removes the specified tag if the entity has the required component.

```lua
RemoveEntityTag(entity: Entity, tagHash: Hash): void
```

## Parameters

- `entity` (Entity): Entity carrying the tag.
- `tagHash` (Hash): Key of the tag to remove.

## Returns

No return value.

## Notes

Experimental client call.
