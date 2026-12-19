---
name: DoesEntityHaveDrawable
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesEntityHaveDrawable

Tests whether the entity has a drawable representation.

```lua
DoesEntityHaveDrawable(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has a drawable representation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityHaveDrawable(PlayerPedId()))
```

See also: UnpinMapEntity
