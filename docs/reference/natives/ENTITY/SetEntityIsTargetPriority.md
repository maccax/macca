---
name: SetEntityIsTargetPriority
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityIsTargetPriority

Changes whether the entity receives targeting priority.

```lua
SetEntityIsTargetPriority(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Experimental client call.
