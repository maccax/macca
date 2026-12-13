---
name: SetEntityInvincible
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityInvincible

Enables or clears invincibility for the entity.

```lua
SetEntityInvincible(entity: Entity, invincible: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `invincible` (boolean): True requests invincibility. False clears the request. Observed values (0, 1).

## Returns

No return value.

## Notes

Client only.

See also: FreezeEntityPosition, SetEntityCollision, SetEntityLoadCollisionFlag
