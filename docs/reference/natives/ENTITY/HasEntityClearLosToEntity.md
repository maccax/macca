---
name: HasEntityClearLosToEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# HasEntityClearLosToEntity

Tests whether there is a clear line of sight from source to target under the selected filters.

```lua
HasEntityClearLosToEntity(source: Entity, target: Entity, losOptionA: boolean, losOptionB: boolean): boolean
```

## Parameters

- `source` (Entity): Handle of the entity at the start of the sight line.
- `target` (Entity): Handle of the target entity.
- `losOptionA` (boolean): False adds filter bit 24 to the sight query. The affected obstruction class is unconfirmed. Observed values (1, 0).
- `losOptionB` (boolean): True adds filter bit 29 to the sight query. The affected obstruction class is unconfirmed. Observed values (1, 0).

## Returns

True if there is a clear line of sight from source to target under the selected filters.

## Notes

Experimental client call.
