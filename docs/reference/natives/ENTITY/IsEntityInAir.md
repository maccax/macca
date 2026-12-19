---
name: IsEntityInAir
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInAir

Tests whether the entity is airborne.

```lua
IsEntityInAir(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is airborne.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInAir(PlayerPedId()))
```

See also: SetEntityShouldFreezeWaitingOnCollision, IsEntityInWater
