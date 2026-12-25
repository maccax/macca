---
name: HasEntityBeenDamagedByRelatedEntity
kind: native
category: ENTITY
status: experimental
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

Checks damage from a source with optional related entity checks.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- first: entity whose damage is checked
-- second: possible source of damage
print(HasEntityBeenDamagedByRelatedEntity(first, second, true, true))
```
