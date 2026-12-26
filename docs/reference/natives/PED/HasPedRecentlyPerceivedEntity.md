---
name: HasPedRecentlyPerceivedEntity
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedRecentlyPerceivedEntity

Checks whether the ped has a recent perception record for the entity.

```lua
HasPedRecentlyPerceivedEntity(ped: Ped, entity: Entity): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `entity` (Entity): Entity in the world.

## Returns

True if the ped has a recent record of perceiving the entity.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- guard: a ped of your script
print(HasPedRecentlyPerceivedEntity(guard, PlayerPedId()))
```
