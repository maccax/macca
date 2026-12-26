---
name: TaskKnockedOutSetTuning
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskKnockedOutSetTuning

Adjusts a tuning value on the knocked-out task.

```lua
TaskKnockedOutSetTuning(ped: Ped, tuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `tuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskKnockedOutSetTuning(PlayerPedId(), 1.0)
```
