---
name: IsEntityAssociatedWithEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAssociatedWithEntity

Tests a relation between two entities using a component of the first and an identifier from the second.

```lua
IsEntityAssociatedWithEntity(entity: Entity, otherEntity: Entity): boolean
```

## Parameters

- `entity` (Entity): Entity to resolve.
- `otherEntity` (Entity): Live entity reference. Its subtype is not confirmed yet.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function related(entity, other)
    return IsEntityAssociatedWithEntity(entity, other)
end
```
