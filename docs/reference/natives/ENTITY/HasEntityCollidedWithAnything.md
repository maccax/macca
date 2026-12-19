---
name: HasEntityCollidedWithAnything
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityCollidedWithAnything

Tests whether the entity has registered a collision.

```lua
HasEntityCollidedWithAnything(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has registered a collision.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityCollidedWithAnything(PlayerPedId()))
```
