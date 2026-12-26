---
name: GetAssociatedEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetAssociatedEntity

Returns the default associated entity or an empty reference.

```lua
GetAssociatedEntity(entity: Entity): Entity
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

The entity associated by default, or an empty reference.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAssociatedEntity(PlayerPedId()))
```
