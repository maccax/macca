---
name: DoesEntityHavePhysics
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesEntityHavePhysics

Tests whether the entity has a physics representation.

```lua
DoesEntityHavePhysics(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has a physics representation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityHavePhysics(PlayerPedId()))
```

See also: IsEntityAnObject
