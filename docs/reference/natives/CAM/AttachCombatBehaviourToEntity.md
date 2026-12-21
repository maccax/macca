---
name: AttachCombatBehaviourToEntity
kind: native
category: CAM
status: stable
confidence: strong
---

# AttachCombatBehaviourToEntity

Attaches a combat behaviour point to an entity while preserving its initial position.

```lua
AttachCombatBehaviourToEntity(behaviourKey: Hash, entity: Entity): void
```

## Parameters

- `behaviourKey` (Hash): Combat behaviour key.
- `entity` (Entity): Valid world entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AttachCombatBehaviourToEntity(behaviourKey, PlayerPedId())
```
