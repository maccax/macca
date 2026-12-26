---
name: RegisterPlayerActionForEntity
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RegisterPlayerActionForEntity

Registers an action for an entity, or counts one more reference to that action.

```lua
RegisterPlayerActionForEntity(actionCode: Hash, entity: Entity, actionOptions: int64): void
```

## Parameters

- `actionCode` (Hash): Key of the action associated with the target.
- `entity` (Entity): Live entity handle.
- `actionOptions` (int64): Two integer parameters packed into a 64-bit value. Their effect remains unclear.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterPlayerActionForEntity(actionCode, PlayerPedId(), 0)
```
