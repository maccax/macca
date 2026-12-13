---
name: ForceEntityAiAndAnimationUpdate
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# ForceEntityAiAndAnimationUpdate

Requests an immediate AI and animation update for the entity.

```lua
ForceEntityAiAndAnimationUpdate(entity: Entity, updateOption: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `updateOption` (boolean): Selects the update path. Its effect on animation timing is unconfirmed. Observed values (1).

## Returns

No return value.

## Notes

Experimental client call.
