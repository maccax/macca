---
name: SetEntityDisableFire
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityDisableFire

Changes fire suppression for the entity.

```lua
SetEntityDisableFire(entity: Entity, disabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Experimental client call.
