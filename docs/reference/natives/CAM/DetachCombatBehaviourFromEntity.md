---
name: DetachCombatBehaviourFromEntity
kind: native
category: CAM
status: stable
confidence: strong
---

# DetachCombatBehaviourFromEntity

Detaches the combat behaviour point from its entity.

```lua
DetachCombatBehaviourFromEntity(behaviourKey: Hash): void
```

## Parameters

- `behaviourKey` (Hash): Combat behaviour key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DetachCombatBehaviourFromEntity(behaviourKey)
```
