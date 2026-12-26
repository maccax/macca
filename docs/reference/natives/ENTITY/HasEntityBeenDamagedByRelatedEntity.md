---
name: HasEntityBeenDamagedByRelatedEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityBeenDamagedByRelatedEntity

Checks damage from a source with optional related entity checks.

```lua
HasEntityBeenDamagedByRelatedEntity(first: Entity, second: Entity, firstOption: boolean, secondOption: boolean): boolean
```

## Parameters

- `first` (Entity): Entity whose damage is checked.
- `second` (Entity): Possible source of damage.
- `firstOption` (boolean): Extends the search to vehicle links.
- `secondOption` (boolean): Additional filter on source links.

## Returns

True if the source damaged the entity, taking any requested checks on related entities into account.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- car: a vehicle of your script
print(HasEntityBeenDamagedByRelatedEntity(car, PlayerPedId(), true, false))
```
