---
name: FreezeEntityPosition
kind: native
category: ENTITY
status: stable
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

Client only. A vehicle released after a freeze stays hanging in the air until something touches it: a small push with ApplyForceToEntityCenterOfMass wakes it up.

## Example

```lua
FreezeEntityPosition(PlayerPedId(), true)
```

See also: IsEntityFrozen, SetEntityCollision, SetEntityInvincible
