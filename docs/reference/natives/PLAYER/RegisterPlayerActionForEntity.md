---
name: RegisterPlayerActionForEntity
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RegisterPlayerActionForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
RegisterPlayerActionForEntity(actionCode, entity, actionOptions)
```
