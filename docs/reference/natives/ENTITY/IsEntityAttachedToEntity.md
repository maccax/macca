---
name: IsEntityAttachedToEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAttachedToEntity

Tests whether the child is attached to the specified parent.

```lua
IsEntityAttachedToEntity(child: Entity, parent: Entity): boolean
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.
- `parent` (Entity): Handle of the entity that carries the child.

## Returns

True if the child is attached to the specified parent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function isCarriedBy(object, ped)
    return IsEntityAttachedToEntity(object, ped)
end
```
