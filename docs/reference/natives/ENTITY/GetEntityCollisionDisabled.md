---
name: GetEntityCollisionDisabled
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityCollisionDisabled

Tests whether collision is disabled for the entity.

```lua
GetEntityCollisionDisabled(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if collision is disabled for the entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityCollisionDisabled(PlayerPedId()))
```

See also: SetEntityCollision, SetEntityCompletelyDisableCollision
