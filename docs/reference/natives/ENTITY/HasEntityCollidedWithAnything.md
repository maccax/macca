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

Client only. Seen in game: true when a car hits a wall or another car.

## Example

```lua
print(HasEntityCollidedWithAnything(PlayerPedId()))
```
