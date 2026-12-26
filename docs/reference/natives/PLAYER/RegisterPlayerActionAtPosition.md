---
name: RegisterPlayerActionAtPosition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RegisterPlayerActionAtPosition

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterPlayerActionAtPosition(actionCode, GetEntityCoords(PlayerPedId()), 0)
```
