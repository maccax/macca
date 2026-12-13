---
name: ScriptOverrideEntityLootTablePermanent
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ScriptOverrideEntityLootTablePermanent

Applies a persistent loot-table override to the entity.

```lua
ScriptOverrideEntityLootTablePermanent(entity: Entity, lootTable: Hash): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `lootTable` (Hash): 32-bit identifier of a loot-table definition. Observed values (1215821373, 1584302644, 1877649644, 168707295, 398909520, 932716534, 937107356, 1163639677, 1856376337, 2123083228).

## Returns

True when the override is accepted.

## Notes

Client only.
