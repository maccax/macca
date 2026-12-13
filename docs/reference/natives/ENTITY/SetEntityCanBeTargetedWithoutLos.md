---
name: SetEntityCanBeTargetedWithoutLos
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityCanBeTargetedWithoutLos

Controls targeting of this entity without line of sight.

```lua
SetEntityCanBeTargetedWithoutLos(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Experimental client call.
