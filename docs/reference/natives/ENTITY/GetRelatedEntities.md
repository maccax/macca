---
name: GetRelatedEntities
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetRelatedEntities

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a collection of entity references from records related to a dynamic entity. Zero indicates no collection.

```lua
GetRelatedEntities(entity: Entity): int64
```

## Parameters

- `entity` (Entity): Handle of the target entity.

## Returns

64-bit value. Zero indicates no collection.

## Notes

Experimental client call.
