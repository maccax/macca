---
name: SetEntityLoadCollisionFlag
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityLoadCollisionFlag

Changes the entity’s request for collision data.

```lua
SetEntityLoadCollisionFlag(entity: Entity, loadCollision: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `loadCollision` (boolean): True requests collision loading for this entity, false clears the flag. Observed values (1, 0).

## Returns

No return value.

## Notes

Client only.

See also: FreezeEntityPosition, SetEntityInvincible, SetEntityShouldFreezeWaitingOnCollision
