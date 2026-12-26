---
name: RegisterPlayerActionAtPosition
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RegisterPlayerActionAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers an action at a point or adds a reference to the existing action.

```lua
RegisterPlayerActionAtPosition(actionCode: Hash, actionPoint: vector3, actionOptions: int64): void
```

## Parameters

- `actionCode` (Hash): Key of the action associated with the target.
- `actionPoint` (vector3): Nonzero world point. Matching allows 0.01 along each axis.
- `actionOptions` (int64): Two integer parameters packed into a 64-bit value. Their effect remains unclear.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RegisterPlayerActionAtPosition(actionCode, actionPoint, actionOptions)
```
