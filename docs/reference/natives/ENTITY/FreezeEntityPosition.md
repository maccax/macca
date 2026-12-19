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

Client and server. A vehicle released after a freeze stays hanging in the air until something touches it: a small push with ApplyForceToEntityCenterOfMass wakes it up. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. A vehicle released in mid-air stays there until ActivatePhysics (checked in game on 20/12/2026).

## Example

```lua
FreezeEntityPosition(PlayerPedId(), true)
```

See also: IsEntityFrozen, SetEntityCollision, SetEntityInvincible
