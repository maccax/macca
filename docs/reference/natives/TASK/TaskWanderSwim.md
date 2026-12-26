---
name: TaskWanderSwim
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskWanderSwim

Lets the ped wander while swimming.

```lua
TaskWanderSwim(ped: Ped, swimTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `swimTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskWanderSwim(PlayerPedId(), 1.0)
```
