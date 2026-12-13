---
name: FreezeEntityPosition
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# FreezeEntityPosition

Freezes the entity at its current position or releases it to move again.

```lua
FreezeEntityPosition(entity: Entity, frozen: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `frozen` (boolean): True freezes the position. False releases the freeze. Observed values (1, 0).

## Returns

No return value.

## Notes

Client only.

See also: IsEntityFrozen, SetEntityCollision, SetEntityInvincible
