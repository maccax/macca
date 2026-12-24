---
name: TaskForceFireAtEntityWhileAiming
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskForceFireAtEntityWhileAiming

Requests fire at an entity while aiming. Duration is in milliseconds. Use -1 for no deadline. The fourth argument identifies a firing pattern.

```lua
TaskForceFireAtEntityWhileAiming(ped: Ped, targetEntity: Entity, durationMs: integer, firingPattern: Hash, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration in milliseconds; -1: no end.
- `firingPattern` (Hash): The hash of a firing pattern; 0: the one of the ped.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
TaskForceFireAtEntityWhileAiming(ped, targetEntity, durationMs, firingPattern, optionA)
```
