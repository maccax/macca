---
name: HasCollisionLoadedAroundEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasCollisionLoadedAroundEntity

Tests whether collision data has loaded around the entity.

```lua
HasCollisionLoadedAroundEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if collision data has loaded around the entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasCollisionLoadedAroundEntity(PlayerPedId()))
```

See also: SetEntityShouldFreezeWaitingOnCollision, FreezeEntityPosition
