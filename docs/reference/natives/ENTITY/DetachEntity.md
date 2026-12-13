---
name: DetachEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# DetachEntity

Detaches the child from its parent and applies the release options.

```lua
DetachEntity(entity: Entity, dynamic: boolean, collisionEnabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `dynamic` (boolean): True requests dynamic behaviour. False clears it. Observed values (0, 1).
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Observed values (1).

## Returns

No return value.

## Notes

Experimental client call.

See also: SetEntityCompletelyDisableCollision, IsEntityAttached, SetEntityAsMissionEntity
