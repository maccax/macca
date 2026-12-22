---
name: GetCollisionNormalOfLastHitForEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetCollisionNormalOfLastHitForEntity

Appears to return the last contact normal on the entity's side, or a zero vector if no contact is available.

```lua
GetCollisionNormalOfLastHitForEntity(entity: Entity): vector3
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Appears to return the last contact normal on the entity's side, or a zero vector if no contact is available.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCollisionNormalOfLastHitForEntity(PlayerPedId()))
```
