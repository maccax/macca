---
name: BindDrawTargetToEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# BindDrawTargetToEntity

Resolves a world entity and updates its associations with an indexed entry.

```lua
BindDrawTargetToEntity(targetId: integer, entity: Entity): void
```

## Parameters

- `targetId` (integer): Valid draw target identifier.
- `entity` (Entity): Entity to resolve.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BindDrawTargetToEntity(0, PlayerPedId())
```
