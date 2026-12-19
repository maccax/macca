---
name: IsEntityAttached
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAttached

Tests whether the entity has an attachment parent.

```lua
IsEntityAttached(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has an attachment parent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityAttached(PlayerPedId()))
```

See also: DetachEntity, DeleteCarriable, AttachEntityToEntity
