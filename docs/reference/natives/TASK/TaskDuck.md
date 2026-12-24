---
name: TaskDuck
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskDuck

Asks the ped to duck. Use 1 to 65,535 ms or -1 for a zero deadline. Longer positive durations are truncated to 16 bits.

```lua
TaskDuck(ped: Ped, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskDuck(PlayerPedId(), 2000)
```
