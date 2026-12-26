---
name: CreatePlayerInteractionForEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CreatePlayerInteractionForEntity

Creates an interaction handle for an entity. Returns zero for a missing entity.

```lua
CreatePlayerInteractionForEntity(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Entity in the world.

## Returns

The entity's interaction handle, or 0 if the entity is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreatePlayerInteractionForEntity(PlayerPedId()))
```
