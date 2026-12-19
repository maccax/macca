---
name: DeleteEntity2
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DeleteEntity2

Removes the specified entity from the world.

```lua
DeleteEntity2(entity: Entity): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

No return value.

## Notes

Client only. The entity is given by value: it does not remove a vehicle, a character or an attached object (tests of 10, 13 and 14/12/2026). Use DeleteEntity. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteEntity2(PlayerPedId())
```

See also: DoesEntityExist, IsEntityDead
