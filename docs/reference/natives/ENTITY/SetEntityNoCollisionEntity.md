---
name: SetEntityNoCollisionEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityNoCollisionEntity

Disables collisions between a specific pair of entities.

```lua
SetEntityNoCollisionEntity(entity: Entity, otherEntity: Entity, pairOption: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `otherEntity` (Entity): Handle of the second entity in the pair.
- `pairOption` (boolean): Selects how the pair restriction is registered. Its lifetime is unconfirmed. Observed values (0, 1).

## Returns

No return value.

## Notes

Experimental client call.

See also: GetEntityBoneIndexByName, HasAnimEventFired, ApplyForceToEntity
