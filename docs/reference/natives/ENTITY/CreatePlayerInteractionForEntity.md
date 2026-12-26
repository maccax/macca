---
name: CreatePlayerInteractionForEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# CreatePlayerInteractionForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates an interaction handle for an entity. Returns zero for a missing entity.

```lua
CreatePlayerInteractionForEntity(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Entity in the world.

## Returns

Creates an interaction handle for an entity. Returns zero for a missing entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(CreatePlayerInteractionForEntity(PlayerPedId()))
```
