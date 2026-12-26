---
name: ScriptOverrideEntityLootTablePermanent
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ScriptOverrideEntityLootTablePermanent

Applies a persistent loot-table override to the entity.

```lua
ScriptOverrideEntityLootTablePermanent(entity: Entity, lootTable: Hash): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `lootTable` (Hash): 32-bit identifier of a loot-table definition. Seen in the game: 1215821373, 1584302644, 1877649644, 168707295, 398909520, 932716534, 937107356, 1163639677, 1856376337, 2123083228.

## Returns

True when the override is accepted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ScriptOverrideEntityLootTablePermanent(PlayerPedId(), lootTable))
```
