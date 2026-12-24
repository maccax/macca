---
name: AttachCombatBehaviourToEntityWithOffset
kind: native
category: CAM
status: stable
confidence: strong
---

# AttachCombatBehaviourToEntityWithOffset

Attaches a combat behaviour to a local point on an entity.

```lua
AttachCombatBehaviourToEntityWithOffset(behaviourKey: Hash, entity: Entity, offset: vector3): void
```

## Parameters

- `behaviourKey` (Hash): Combat behaviour key.
- `entity` (Entity): Valid world entity.
- `offset` (vector3): Offset in the entity's local axes.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function attachBehaviour(behaviour, entity)
    AttachCombatBehaviourToEntityWithOffset(behaviour, entity, vector3(0.0, 0.0, 0.0))
end
```
