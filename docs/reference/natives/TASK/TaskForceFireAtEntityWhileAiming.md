---
name: TaskForceFireAtEntityWhileAiming
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskForceFireAtEntityWhileAiming

Requests firing at an entity while the ped is aiming.

```lua
TaskForceFireAtEntityWhileAiming(ped: Ped, targetEntity: Entity, mode: integer, firingFlags: uint32, optionA: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `firingFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskForceFireAtEntityWhileAiming(PlayerPedId(), PlayerPedId(), 0, 0, true)
```
